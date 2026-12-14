use colored::Colorize;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process;

use crate::comment;
use crate::git_utils;
use crate::github;
use crate::hash_cache;
use crate::ignore::IgnoreRules;
use crate::output::{
    eprint_coverage_line, eprint_summary, findings, print_check_markdown, print_coverage_line,
    print_findings_csv, print_findings_table, print_summary,
};
use crate::parser;
use crate::types;
use crate::validator::compute_coverage_checked;

use crate::config::is_legacy_layout;

use super::{
    SpecValidationOutcome, compute_exit_code, create_drift_issues, exit_with_status,
    filter_by_status, filter_specs, load_and_discover, run_validation_with_suppressions,
};

fn suppressed_warning_summary(detail: &serde_json::Value) -> String {
    let clean = |field: &str| {
        detail[field]
            .as_str()
            .unwrap_or("unknown")
            .replace(['\r', '\n'], " ")
    };
    format!(
        "{} [{}; {}]: {}",
        clean("spec"),
        clean("category"),
        clean("source"),
        clean("warning")
    )
}

/// Fold the staleness entries into the warning list the tabular formats render.
///
/// Staleness findings are counted in `effective_warnings` and therefore drive
/// the exit code, but they live in `stale_entries` rather than `all_warnings` —
/// so a `--format csv --stale` run could exit 1 over git drift and emit a CSV
/// with no row explaining it. The row count now matches the warning count the
/// summary states.
///
/// `git_drift` entries carry no `message` field; their text is composed the
/// same way the terminal renderer composes it.
fn warnings_with_staleness(
    mut warnings: Vec<String>,
    stale_entries: &[serde_json::Value],
) -> Vec<String> {
    for entry in stale_entries {
        let spec = entry["spec"].as_str().unwrap_or("unknown");
        match entry["message"].as_str() {
            Some(message) => warnings.push(format!("{spec}: {message}")),
            None => warnings.push(format!(
                "{spec}: spec is {} commits behind source files",
                entry["commits_behind"].as_u64().unwrap_or(0)
            )),
        }
    }
    warnings
}

fn print_suppressed_markdown(details: &[serde_json::Value]) {
    if details.is_empty() {
        return;
    }
    println!("\n### Suppressed warnings\n");
    for detail in details {
        println!("- {}", suppressed_warning_summary(detail));
    }
}

fn append_suppressed_markdown(body: &mut String, details: &[serde_json::Value]) {
    if details.is_empty() {
        return;
    }
    body.push_str("\n### Suppressed warnings\n\n");
    for detail in details {
        body.push_str("- ");
        body.push_str(&suppressed_warning_summary(detail));
        body.push('\n');
    }
}

/// Emit the check result when repair stops before normal validation starts.
fn exit_failed_fix(
    format: types::OutputFormat,
    failures: &[String],
    stale_entries: &[serde_json::Value],
) -> ! {
    use types::OutputFormat::*;
    let warnings = warnings_with_staleness(Vec::new(), stale_entries);
    match format {
        Text => {} // The repair already printed the underlying error to stderr.
        Json => {
            let output = serde_json::json!({
                "passed": false,
                "errors": failures,
                "warnings": [],
                "notices": [],
                "stale": stale_entries,
                "specs_checked": 0,
            });
            println!("{}", serde_json::to_string_pretty(&output).unwrap());
        }
        Csv => print_findings_csv(&findings(failures, &warnings, &[])),
        Table => print_findings_table(&findings(failures, &warnings, &[])),
        Markdown | Github => {
            // Validation has not run, so there are no coverage or pass counts to render.
            println!("## SpecSync repair failed\n\n### Errors\n");
            for failure in failures {
                println!("- {failure}");
            }
            if !warnings.is_empty() {
                println!("\n### Warnings\n");
                for warning in warnings {
                    println!("- {warning}");
                }
            }
        }
    }
    process::exit(1);
}

fn checked_coverage_or_exit(
    root: &Path,
    spec_files: &[PathBuf],
    config: &types::SpecSyncConfig,
    format: types::OutputFormat,
) -> types::CoverageReport {
    coverage_result_or_exit(compute_coverage_checked(root, spec_files, config), format)
}

/// The shared consumption point of a computed coverage measurement: an
/// inconclusive measurement is an error exit with the same shape as before the
/// measurement moved to a background thread.
fn coverage_result_or_exit(
    result: Result<types::CoverageReport, String>,
    format: types::OutputFormat,
) -> types::CoverageReport {
    result.unwrap_or_else(|error| {
        let message = format!("Coverage inconclusive: {error}");
        match format {
            types::OutputFormat::Json => {
                let output = serde_json::json!({
                    "passed": false,
                    "valid": false,
                    "inconclusive": true,
                    "error": message,
                    "errors": [message],
                    "warnings": [],
                    "notices": [],
                    "stale": [],
                    "specs_checked": 0,
                });
                println!("{}", serde_json::to_string_pretty(&output).unwrap());
            }
            _ => eprintln!("{} {message}", "error:".red().bold()),
        }
        process::exit(1);
    })
}

/// Files whose contents affect validation globally rather than through a single
/// spec's frontmatter: the resolved config file and every file in the schema
/// directory. A change to any of these must invalidate the unchanged-skip —
/// otherwise a migration that drops a documented column, or a newly-added
/// custom rule, is silently skipped on the default incremental `check` path
/// (a false-PASS) and only surfaces under `--force`.
fn global_validation_inputs(root: &Path, config: &types::SpecSyncConfig) -> Vec<String> {
    let normalize = |p: &Path| -> String {
        p.strip_prefix(root)
            .unwrap_or(p)
            .to_string_lossy()
            .replace('\\', "/")
    };
    let mut inputs: Vec<String> = Vec::new();
    if let Some(cfg) = &config.config_path {
        inputs.push(normalize(cfg));
    }
    // Listed only by the project rule, so a schema folder that leads out adds nothing
    // (REQ-cmd-check-022).
    if let Some(dir) = &config.schema_dir
        && let Ok(entries) = crate::util::read_project_dir(root, &root.join(dir))
    {
        for path in entries {
            if path.is_file() {
                inputs.push(normalize(&path));
            }
        }
    }
    inputs.sort();
    inputs
}

fn spec_inventory(root: &Path, spec_files: &[PathBuf]) -> Vec<String> {
    spec_files
        .iter()
        .map(|path| {
            path.strip_prefix(root)
                .unwrap_or(path)
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect()
}

fn print_replayed_snapshots(snapshots: &[hash_cache::CachedValidationSnapshot]) {
    for snapshot in snapshots {
        if !snapshot.has_findings() {
            continue;
        }
        println!("\n{}", snapshot.spec_path.bold());
        println!("  {} cached result", "ℹ".cyan());
        for error in &snapshot.errors {
            println!("  {} {error}", "✗".red());
        }
        for warning in &snapshot.warnings {
            println!("  {} {warning}", "⚠".yellow());
        }
        for notice in &snapshot.notices {
            println!("  {} {notice}", "⊘".cyan());
        }
    }
}

fn merge_replayed_snapshots(
    snapshots: &[hash_cache::CachedValidationSnapshot],
    errors: &mut Vec<String>,
    warnings: &mut Vec<String>,
    notices: &mut Vec<String>,
) -> (usize, usize, usize, usize) {
    let mut passed = 0usize;
    let mut extra_errors = 0usize;
    let mut extra_warnings = 0usize;
    for snapshot in snapshots {
        extra_errors += snapshot.errors.len();
        extra_warnings += snapshot.warnings.len();
        if snapshot.errors.is_empty() {
            passed += 1;
        }
        let prefix = &snapshot.spec_path;
        errors.extend(
            snapshot
                .errors
                .iter()
                .map(|error| format!("{prefix}: {error} (cached)")),
        );
        warnings.extend(
            snapshot
                .warnings
                .iter()
                .map(|warning| format!("{prefix}: {warning} (cached)")),
        );
        notices.extend(
            snapshot
                .notices
                .iter()
                .map(|notice| format!("{prefix}: {notice} (cached)")),
        );
    }
    (snapshots.len(), passed, extra_errors, extra_warnings)
}

fn record_validation_snapshots(
    cache: &mut hash_cache::HashCache,
    root: &Path,
    global_inputs: &[String],
    inventory: &[String],
    outcomes: Vec<SpecValidationOutcome>,
) {
    // Each spec's record is independent work over read-only inputs, so the digests run in
    // parallel and merge back in order: `collect` preserves the outcome order, and the cache is
    // a BTreeMap, so the merged state does not depend on when any one spec finished.
    //
    // A dedicated capped pool, like validation: on this shared host wider pools lose — the
    // co-located work and the host's serialised file-op path mean extra threads mostly add
    // kernel wait and context switches. A paired same-window sweep measured monotone worse
    // from four up (T2 297 / T3 315 / T4 328 / T6 417 / T8 484 ms medians) and T2 beat T4 in
    // 21/21 interleaved pairs.
    use rayon::prelude::*;
    let record_threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .clamp(1, 4);
    type Collected = (
        String,
        Option<hash_cache::CachedValidationSnapshot>,
        std::collections::BTreeMap<String, Option<String>>,
    );
    let collect = || -> Vec<Collected> {
        outcomes
            .into_par_iter()
            .map(|outcome| {
                let mut recent = std::collections::BTreeMap::new();
                let (rel, snapshot) = hash_cache::build_recorded_snapshot(
                    root,
                    &outcome.spec_file,
                    global_inputs,
                    inventory,
                    hash_cache::ValidationDiagnostics {
                        errors: outcome.errors,
                        warnings: outcome.warnings,
                        notices: outcome.notices,
                    },
                    &mut recent,
                );
                (rel, snapshot, recent)
            })
            .collect()
    };
    let recorded = match rayon::ThreadPoolBuilder::new()
        .num_threads(record_threads)
        .build()
    {
        Ok(pool) => pool.install(collect),
        Err(_) => collect(),
    };
    for (rel, snapshot, recent) in recorded {
        cache.merge_recorded(rel, snapshot, recent);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn cmd_check(
    root: &Path,
    strict: bool,
    enforcement: Option<types::EnforcementMode>,
    require_coverage: Option<usize>,
    format: types::OutputFormat,
    fix: bool,
    dry_run: bool,
    backup: bool,
    force: bool,
    create_issues: bool,
    explain: bool,
    stale: Option<Option<usize>>,
    spec_filters: &[String],
    exclude_status: &[String],
    only_status: &[String],
) {
    use hash_cache::{ChangeClassification, ChangeKind};
    use types::OutputFormat::*;

    // Auto-detect legacy 3.x layout and suggest migration
    if is_legacy_layout(root) && matches!(format, Text) {
        eprintln!(
            "{} Legacy 3.x layout detected (config files at project root).",
            "⚠".yellow()
        );
        eprintln!(
            "  Run {} to upgrade to v4.0.0 (.specsync/ directory structure, TOML config).",
            "specsync migrate".cyan()
        );
        eprintln!(
            "  Use {} to preview changes without modifying files.\n",
            "specsync migrate --dry-run".dimmed()
        );
    }

    // The cache lives in the project's local state folder outside the work tree, so whatever a
    // repository ships at `.specsync/hashes.json` is never looked at (REQ-cmd-check-021). When
    // that folder cannot be found or holds something the cache will not read or write, say so
    // once, before anything can end the run, then run as with no cache (REQ-cmd-check-018).
    let cache_refusal = hash_cache::HashCache::refusal(root);
    if let Some(reason) = &cache_refusal {
        eprintln!(
            "{} hash cache not used: {reason}",
            "warning:".yellow().bold()
        );
    }

    // One consistent view of the tree for the whole run, record phase included: the same spec,
    // companion and source files are read several times per run, and the confined read memo
    // serves the later reads — including the record digests — from the first. The recorded
    // snapshot then binds to the exact bytes validation saw; a mid-run change surfaces as a
    // replay mismatch on the next run, which re-validates. `--fix` runs never enable it because
    // the run itself writes specs mid-flight.
    if !fix {
        crate::util::begin_consistent_reads();
    }

    // Warm the process-lifetime unmerged-paths cache while discovery, classification and the
    // lost-requirements pass run: the first validation worker that asks `cached_unmerged_paths`
    // would otherwise pay the `git diff --diff-filter=U` spawn itself (~10-25ms of child-process
    // wall time on a loaded host). The answer is the same one the cache would have produced at
    // first ask — the cache is process-scoped either way — and a spawn failure leaves the cache
    // empty, so consumers simply compute it themselves exactly as before. Detached: a run that
    // ends before anyone asks loses nothing.
    {
        let warm_root = root.to_path_buf();
        let _ = std::thread::Builder::new()
            .name("unmerged-paths-warm".to_string())
            .spawn(move || {
                let _ = crate::merge::cached_unmerged_paths(&warm_root);
            });
    }

    // Warm the lost-requirements guard + default-branch facts (five independent read-only Git
    // spawns) on a background thread now: at the strict lost-req phase the run joins them
    // instead of fetching, so the fetch overlaps discovery and classification instead of
    // sitting serially in front of the comparison. A spawn failure leaves `None` and the
    // phase fetches inline exactly as before; a run that exits before the phase loses nothing
    // (the handle drops detached, like the unmerged-paths warm above).
    let lost_req_warm = if strict {
        crate::change::LostRequirementsWarm::spawn(root)
    } else {
        None
    };

    // Always allow the empty-specs case through: `check` handles it itself below,
    // where a requested coverage/enforcement gate is still evaluated (the shared
    // early-exit would `exit(0)` and silently pass the gate — and emit a non-JSON
    // message under --format json). Default warn mode still exits 0 there.
    let (config, all_spec_files) = load_and_discover(root, true);
    let spec_files = filter_specs(root, &all_spec_files, spec_filters);
    let spec_files = filter_by_status(root, &spec_files, exclude_status, only_status);
    // CLI --enforcement flag overrides config; --strict implies strict enforcement.
    let enforcement = enforcement.unwrap_or(if strict {
        types::EnforcementMode::Strict
    } else {
        config.enforcement
    });

    // Spec name filters that matched nothing are an error — don't fall through
    // to the misleading "No spec files found" message when specs do exist.
    if spec_files.is_empty() && !spec_filters.is_empty() && !all_spec_files.is_empty() {
        match format {
            Json => {
                let output = serde_json::json!({
                    "passed": false,
                    "errors": [format!("No specs matched: {}", spec_filters.join(", "))],
                    "warnings": [],
                    "notices": [],
                    "stale": [],
                    "specs_checked": 0,
                });
                println!("{}", serde_json::to_string_pretty(&output).unwrap());
            }
            _ => {
                // filter_specs already printed the "No specs matched: ..." warning
                eprintln!(
                    "{} no specs matched the given filter(s) ({} spec file(s) exist)",
                    "error:".red().bold(),
                    all_spec_files.len()
                );
            }
        }
        process::exit(1);
    }

    // Historical requirement loss belongs to the project, so neither spec filters nor
    // a cached per-spec result can account for it. Opted-out projects keep drift-only checks.
    // A branch that switches SDD off is not opted out while its comparison base has it on.
    let mut history_errors = Vec::new();
    let mut history_notices = Vec::new();
    if strict && crate::change::sdd_enabled_here_or_at_comparison_base(root) {
        let lost_req = match lost_req_warm {
            Some(warm) => {
                crate::change::project_lost_requirements_warm(root, "specsync check --strict", warm)
            }
            None => crate::change::project_lost_requirements(root, "specsync check --strict"),
        };
        match lost_req {
            Ok(Some(note)) => history_notices.push(note),
            Ok(None) => {}
            Err(error) => history_errors.push(error),
        }
    }

    if matches!(format, Text) {
        for error in &history_errors {
            eprintln!("{} {error}", "error:".red().bold());
        }
        for notice in &history_notices {
            println!("  {} {notice}", "ℹ".cyan());
        }
    }

    if spec_files.is_empty() {
        // No specs to validate — but a requested gate must still be evaluated
        // against source coverage. Otherwise `check --require-coverage N`,
        // `--enforcement enforce-new`, or `--strict` silently PASS in exactly the
        // state they exist to catch: a project with source code but no specs (the
        // default state right after `specsync init`). Default mode (warn, no gate)
        // still exits 0 with the informational message.
        let coverage = checked_coverage_or_exit(root, &spec_files, &config, format);
        let mut exit_code = compute_exit_code(
            history_errors.len(),
            0,
            strict,
            enforcement,
            &coverage,
            require_coverage,
        );
        // The comment above states the intent; `--strict` did not deliver it.
        // `compute_exit_code` escalates WARNINGS under `--strict`, and a project
        // with no specs produces none — so `check --strict` exited 0 over real
        // source with zero coverage, printing no number at all, while `coverage`
        // on the same tree reported 0%. A caller who asked for strict validation
        // of a tree that was never measured should not be told it is clean.
        //
        // Confined to a tree that actually has source: an empty project, or one
        // whose specs simply have not been generated yet and has nothing to
        // measure, still exits 0.
        if strict && coverage.total_source_files > 0 {
            exit_code = 1;
        }
        match format {
            Json => {
                let output = serde_json::json!({
                    "passed": exit_code == 0,
                    "errors": history_errors,
                    "warnings": [],
                    "notices": history_notices,
                    "stale": [],
                    "specs_checked": 0,
                    // Without these a consumer sees `specs_checked: 0` and cannot
                    // tell an empty project from one with source and no specs.
                    // `coverage_percent` is null when there was nothing to
                    // measure — a machine consumer must not read that as 100
                    // (#582).
                    "total_source_files": coverage.total_source_files,
                    "coverage_percent": coverage.file_coverage_percent(),
                });
                println!("{}", serde_json::to_string_pretty(&output).unwrap());
            }
            Markdown | Github => {
                println!("## SpecSync Check Results\n");
                println!("No spec files found. Run `specsync generate` to scaffold specs.");
                for finding in findings(&history_errors, &[], &history_notices) {
                    println!("- {}: {}", finding.severity, finding.message);
                }
            }
            Text | Table => {
                let abs_specs = root.join(&config.specs_dir);
                println!(
                    "No spec files found in {}/. Run `specsync generate` to scaffold specs.",
                    abs_specs.display()
                );
                // Always show the number. Printing it only on failure is how a
                // tree with source and zero specs produced a log containing
                // nothing to notice.
                print_coverage_line(&coverage);
                if matches!(format, Table)
                    && (!history_errors.is_empty() || !history_notices.is_empty())
                {
                    print_findings_table(&findings(&history_errors, &[], &history_notices));
                }
            }
            Csv => {
                // A well-formed CSV with zero rows, not empty output: the
                // header proves the renderer ran and found nothing, which is a
                // different claim from producing nothing at all.
                print_findings_csv(&findings(&history_errors, &[], &history_notices));
                let abs_specs = root.join(&config.specs_dir);
                eprintln!(
                    "No spec files found in {}/. Run `specsync generate` to scaffold specs.",
                    abs_specs.display()
                );
                eprint_coverage_line(&coverage);
            }
        }
        process::exit(exit_code);
    }

    // Load hash cache and classify changes for each spec.
    let mut cache = hash_cache::HashCache::load(root);
    // Config + schema files affect validation globally (not via one spec's
    // frontmatter), so track them separately from per-spec hashes.
    let global_inputs = global_validation_inputs(root, &config);
    let inventory = spec_inventory(root, &spec_files);
    // The cache skips re-VALIDATION of unchanged specs, not merely
    // re-extraction. A skip is only honest when the previous findings are
    // still stored and still bind to the current inputs; otherwise the spec
    // is re-validated. Findings themselves live in `HashCache.snapshots`.
    let (specs_to_validate, change_classifications, replayed) = if force
        || strict
        || !spec_filters.is_empty()
    {
        (spec_files.clone(), Vec::new(), Vec::new())
    } else if fix {
        // --fix bypasses the unchanged-skip: an explicit fix request must
        // never be a silent no-op because a previous (failing or warning) run
        // recorded the hashes.
        let classifications = hash_cache::classify_all_changes(root, &spec_files, &cache);
        (spec_files.clone(), classifications, Vec::new())
    } else {
        let classifications = hash_cache::classify_all_changes(root, &spec_files, &cache);
        let global_changed = global_inputs.iter().any(|p| cache.is_changed(root, p));
        if global_changed {
            // A schema or config file changed since the cache was written — a
            // spec whose own files are unchanged may still now be stale (e.g. a
            // migration dropped a documented column, or a new custom rule was
            // added). Re-validate everything rather than trust the stale skip.
            (spec_files.clone(), classifications, Vec::new())
        } else {
            let changed: HashSet<PathBuf> = classifications
                .iter()
                .map(|classification| classification.spec_path.clone())
                .collect();
            let mut to_validate = Vec::new();
            let mut replayed = Vec::new();
            for spec in &spec_files {
                if changed.contains(spec) {
                    to_validate.push(spec.clone());
                    continue;
                }
                match cache.replayable_validation_snapshot(root, spec, &global_inputs, &inventory) {
                    Some(snapshot) => replayed.push(snapshot.clone()),
                    None => to_validate.push(spec.clone()),
                }
            }
            (to_validate, classifications, replayed)
        }
    };

    let skipped = spec_files.len() - specs_to_validate.len();
    if skipped > 0 && matches!(format, Text) {
        println!(
            "{} Skipped {skipped} unchanged spec(s) (use --force/--no-cache to re-validate all)",
            "⊘".cyan()
        );
        if let Some(cache_path) = hash_cache::HashCache::cache_path(root) {
            println!("  {} Cache: {}\n", "ℹ".dimmed(), cache_path.display());
        }
    }

    let replayed_has_findings = replayed.iter().any(|snapshot| snapshot.has_findings());
    if specs_to_validate.is_empty() && !replayed_has_findings && matches!(format, Text) {
        println!("{}", "All specs unchanged — nothing to validate.".green());
        let coverage = checked_coverage_or_exit(root, &spec_files, &config, format);
        print_coverage_line(&coverage);
        // A warm cache skips spec RE-validation. Coverage/enforcement gates
        // still run against freshly computed coverage so an unchanged tree
        // cannot flip a failing --require-coverage / --enforcement gate to
        // exit 0. Findings are empty here only because every skipped spec
        // replayed a stored snapshot with none — not because the skip itself
        // means "no problems".
        let exit_code = compute_exit_code(0, 0, strict, enforcement, &coverage, require_coverage);
        process::exit(exit_code);
    }

    // Report staleness from change classifications
    let mut stale_entries: Vec<serde_json::Value> = Vec::new();
    let mut staleness_warnings: usize = 0;
    let mut requirements_stale_specs: Vec<ChangeClassification> = Vec::new();

    for classification in &change_classifications {
        let spec_rel = classification
            .spec_path
            .strip_prefix(root)
            .unwrap_or(&classification.spec_path)
            .to_string_lossy()
            .to_string();

        // Reported only against a real baseline: a cold cache classifies every
        // companion as changed so that everything is re-validated, but saying
        // so out loud would put one warning per spec in every CI run, where the
        // cache is always cold. Selection is unaffected — the spec is still
        // re-validated either way.
        if classification.reportable(&ChangeKind::Requirements) {
            if matches!(format, Text) {
                println!(
                    "  {} {spec_rel}: requirements changed — spec may need re-validation",
                    "⚠".yellow()
                );
            }
            stale_entries.push(serde_json::json!({
                "spec": spec_rel,
                "reason": "requirements_changed",
                "message": "requirements changed — spec may need re-validation"
            }));
            staleness_warnings += 1;
            requirements_stale_specs.push(classification.clone());
        }

        if classification.reportable(&ChangeKind::Companion) && matches!(format, Text) {
            println!(
                "  {} {spec_rel}: companion file updated (hash refreshed)",
                "ℹ".cyan()
            );
        }
    }

    if staleness_warnings > 0 && matches!(format, Text) {
        println!(); // spacing after staleness messages
    }

    // Requirements drift requires human/agent review; spec-sync never invokes a
    // provider or executes a configured command.
    if !requirements_stale_specs.is_empty() && matches!(format, Text) && !fix {
        println!("  Review the affected specs directly or ask your coding agent to update them.\n");
    }

    let ignore_rules = IgnoreRules::load(root);

    if dry_run && !fix {
        eprintln!(
            "{} --dry-run has no effect without --fix (nothing to preview)",
            "⚠".yellow()
        );
    }

    // If --fix is requested, auto-add undocumented exports to specs
    if fix {
        if backup && !dry_run {
            // The backup tree is written through the confined project write: a committed
            // `backup-fix`, or a file in it, linked out of the repository is refused and `--fix`
            // stops before it changes a spec (REQ-cmd-check-020).
            let backup_dir = root.join(".specsync/backup-fix");
            if let Err(e) = crate::util::create_project_dir(root, &backup_dir) {
                let message = format!(
                    "Failed to create backup directory {}: {e}",
                    backup_dir.display()
                );
                eprintln!("{} {message}", "✗".red());
                eprintln!("  Aborting --fix to avoid data loss. Fix the backup path and retry.");
                exit_failed_fix(format, &[message], &stale_entries);
            }
            let mut backed_up = 0usize;
            for spec_file in &specs_to_validate {
                let rel = match spec_file.strip_prefix(root) {
                    Ok(r) => r,
                    Err(_) => {
                        let message = format!(
                            "Cannot backup {}: path is not under project root",
                            spec_file.display()
                        );
                        eprintln!("{} {message}", "✗".red());
                        exit_failed_fix(format, &[message], &stale_entries);
                    }
                };
                let dest = backup_dir.join(rel);
                let copied = crate::util::read_project_bytes(
                    root,
                    spec_file,
                    crate::util::MAX_SPEC_FILE_BYTES,
                )
                .and_then(|bytes| crate::util::write_project_file(root, &dest, &bytes));
                if let Err(e) = copied {
                    let message = format!("Failed to backup {}: {e}", spec_file.display());
                    eprintln!("{} {message}", "✗".red());
                    eprintln!("  Aborting --fix to avoid data loss.");
                    exit_failed_fix(format, &[message], &stale_entries);
                }
                backed_up += 1;
            }
            if matches!(format, Text) {
                println!(
                    "{} Backed up {} spec(s) to {}\n",
                    "✓".green(),
                    backed_up,
                    backup_dir.display()
                );
            }
        }

        let outcome = auto_fix_specs(
            root,
            &specs_to_validate,
            &config,
            dry_run,
            matches!(format, Text),
        );
        if outcome.fixed > 0 && matches!(format, Text) {
            let verb = if dry_run {
                "Would auto-add"
            } else {
                "Auto-added"
            };
            println!(
                "{} {verb} exports to {} spec(s)\n",
                "✓".green(),
                outcome.fixed
            );
        }
        // Reported on stderr in every format — a machine consumer asked for a
        // mutation too, and `passed: true` must not be the only thing it sees.
        if !outcome.failures.is_empty() {
            for failure in &outcome.failures {
                eprintln!("{} {failure}", "error:".red().bold());
            }
            eprintln!(
                "{} --fix could not repair {} spec(s)",
                "error:".red().bold(),
                outcome.failures.len()
            );
            exit_failed_fix(format, &outcome.failures, &stale_entries);
        }
    }

    let collect = !matches!(format, Text);
    if !collect {
        print_replayed_snapshots(&replayed);
    }
    // Hide the coverage measurement under the validation pool: it is a read-only
    // traversal of the tree whose result is first consumed by the gate below, where
    // the join collects it. Nothing prints or exits between here and there, so the
    // output order is unchanged; a thread that could not start (or panicked) falls
    // back to the inline computation. `--fix` rewrites specs between these two
    // points, so fix runs keep the original inline order.
    let coverage_warm = if !fix {
        let (warm_root, warm_specs, warm_config) =
            (root.to_path_buf(), spec_files.clone(), config.clone());
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .name("coverage-warm".to_string())
            .spawn(move || {
                let _ = tx.send(compute_coverage_checked(
                    &warm_root,
                    &warm_specs,
                    &warm_config,
                ));
            })
            .is_ok()
            .then_some(rx)
    } else {
        None
    };
    // Warm the history-fragment reads under the validation pool: each validated spec's
    // `history/` fragments are read once per run by the validation scan, and on this host
    // the opens cost more than the bytes. A background thread fills the in-flight content
    // memo while the pool still has I/O slack; the scan's reads become memo hits. Same
    // answers either way — refusals and absences are never memoised, so the scan re-reads
    // them live. `--fix` never enables the memo, so fix runs skip the warm.
    if !fix {
        let (warm_root, warm_specs) = (root.to_path_buf(), specs_to_validate.clone());
        let _ = std::thread::Builder::new()
            .name("history-warm".to_string())
            .spawn(move || {
                crate::change::warm_history_fragment_reads(&warm_root, &warm_specs);
            });
    }
    let mut outcomes = Vec::new();
    let (
        mut total_errors,
        mut total_warnings,
        mut passed,
        mut total,
        mut all_errors,
        mut all_warnings,
        mut all_notices,
        suppressed_warnings,
    ) = run_validation_with_suppressions(
        root,
        &specs_to_validate,
        &all_spec_files,
        &config,
        collect,
        explain,
        &ignore_rules,
        Some(&mut outcomes),
    );
    let (replayed_specs, replayed_passed, replayed_errors, replayed_warnings) =
        merge_replayed_snapshots(
            &replayed,
            &mut all_errors,
            &mut all_warnings,
            &mut all_notices,
        );
    total += replayed_specs;
    passed += replayed_passed;
    total_errors += replayed_errors;
    total_warnings += replayed_warnings;
    total_errors += history_errors.len();
    all_notices.extend(history_notices);
    // Git-based staleness detection (--stale flag)
    let stale_threshold = stale.map(|opt| opt.unwrap_or(5));
    let mut git_stale_warnings: usize = 0;
    let mut git_stale_entries: Vec<serde_json::Value> = Vec::new();

    // `--stale` is an explicit request for a git-history answer. When there is
    // no history, the honest reply is "could not check", not silence — the old
    // `is_git_repo`-only guard skipped the whole block on an unborn HEAD and
    // printed nothing, which reads exactly like "checked, found nothing" (#572).
    // Reported as a warning, the same weight a real drift finding carries here,
    // so `--strict` fails and a plain `check --stale` still exits 0 as it does
    // for genuinely drifted specs.
    let history_missing = stale_threshold.and_then(|_| git_utils::missing_history(root));
    if let Some(missing) = history_missing {
        git_stale_warnings += 1;
        if matches!(format, types::OutputFormat::Text) {
            println!(
                "  {} staleness not checked: {} — `--stale` needs git history",
                "⚠".yellow(),
                missing.reason(),
            );
            println!();
        }
        git_stale_entries.push(serde_json::json!({
            "spec": serde_json::Value::Null,
            "reason": "history_unavailable",
            "detail": missing.reason(),
            "commits_behind": serde_json::Value::Null,
            "drifted_files": [],
        }));
    }

    if let Some(threshold) = stale_threshold
        && history_missing.is_none()
    {
        for spec_file in &spec_files {
            let content = match crate::util::read_project_string(
                root,
                spec_file,
                crate::util::MAX_SPEC_FILE_BYTES,
            ) {
                Ok(c) => c.replace("\r\n", "\n"),
                Err(_) => continue,
            };
            let parsed = match parser::parse_frontmatter(&content) {
                Some(p) => p,
                None => continue,
            };
            let fm = &parsed.frontmatter;
            if fm.files.is_empty() {
                continue;
            }

            let rel_spec = spec_file
                .strip_prefix(root)
                .unwrap_or(spec_file)
                .to_string_lossy()
                .to_string();

            let spec_commit = match git_utils::spec_baseline(root, &rel_spec) {
                git_utils::SpecBaseline::Commit(commit) => commit,
                // History exists; this spec is just not in it yet, so there is
                // nothing for it to be behind.
                git_utils::SpecBaseline::Untracked => continue,
                // Guarded above; only reachable if history vanished mid-run.
                // Warn rather than skip — that skip was the bug.
                git_utils::SpecBaseline::Missing(missing) => {
                    git_stale_warnings += 1;
                    git_stale_entries.push(serde_json::json!({
                        "spec": rel_spec,
                        "reason": "history_unavailable",
                        "detail": missing.reason(),
                        "commits_behind": serde_json::Value::Null,
                        "drifted_files": [],
                    }));
                    continue;
                }
            };

            let mut max_behind: usize = 0;
            let mut drifted_files: Vec<(String, usize)> = Vec::new();
            let mut unmeasurable_files: Vec<String> = Vec::new();
            for source_file in &fm.files {
                let absolute = root.join(source_file);
                // Absent or a directory: nothing for git to compare. Skipping
                // silently left `max_behind` at 0 and reported the spec current
                // — the same defect as `stale` and `report`, which is why all
                // three are corrected together rather than where it was noticed.
                if !absolute.exists() || crate::exports::files_entry_is_directory(&absolute) {
                    unmeasurable_files.push(source_file.clone());
                    continue;
                }
                let behind = git_utils::git_commits_since(root, &spec_commit, source_file);
                if behind >= threshold {
                    drifted_files.push((source_file.clone(), behind));
                }
                max_behind = max_behind.max(behind);
            }

            // Disclose what could not be measured even when something could:
            // a spec citing two files where one was deleted still yields a
            // number, and presenting that number alone implies the whole spec
            // was checked.
            if !unmeasurable_files.is_empty() && matches!(format, types::OutputFormat::Text) {
                let module = fm.module.as_deref().unwrap_or(&rel_spec);
                println!(
                    "  {} {module}: drift unknown for {} — {}",
                    "?".yellow(),
                    if unmeasurable_files.len() == 1 {
                        "1 cited file".to_string()
                    } else {
                        format!("{} cited files", unmeasurable_files.len())
                    },
                    unmeasurable_files.join(", ")
                );
            }

            if max_behind >= threshold {
                git_stale_warnings += 1;
                if matches!(format, types::OutputFormat::Text) {
                    let module = fm.module.as_deref().unwrap_or(&rel_spec);
                    println!(
                        "  {} {module}: spec is {max_behind} commits behind source files",
                        "⚠".yellow()
                    );
                    for (file, behind) in &drifted_files {
                        println!(
                            "      {} {file} ({behind} commit{})",
                            "→".dimmed(),
                            if *behind == 1 { "" } else { "s" },
                        );
                    }
                }
                let details: Vec<serde_json::Value> = drifted_files
                    .iter()
                    .map(|(f, n)| serde_json::json!({"file": f, "commits_behind": n}))
                    .collect();
                git_stale_entries.push(serde_json::json!({
                    "spec": rel_spec,
                    "reason": "git_drift",
                    "commits_behind": max_behind,
                    "drifted_files": details,
                }));
            }
        }

        if git_stale_warnings > 0 && matches!(format, types::OutputFormat::Text) {
            println!();
        }
    }
    stale_entries.extend(git_stale_entries);

    // Include staleness warnings in total when --strict
    let effective_warnings = total_warnings + staleness_warnings + git_stale_warnings;
    let coverage = match coverage_warm.and_then(|rx| rx.recv().ok()) {
        Some(result) => coverage_result_or_exit(result, format),
        None => {
            coverage_result_or_exit(compute_coverage_checked(root, &spec_files, &config), format)
        }
    };

    // Update hash cache after validation (only when no errors).
    // Specs with warnings are still cached. Their findings are stored in
    // snapshots and replayed on the next unchanged run — the skip is a skip
    // of re-validation, not a claim that there were no problems. --fix,
    // --strict, and --force still bypass the skip so an explicit request
    // never trusts hashes alone.
    if total_errors == 0 && cache_refusal.is_none() {
        record_validation_snapshots(&mut cache, root, &global_inputs, &inventory, outcomes);
        hash_cache::update_cache(root, &specs_to_validate, &mut cache);
        // Record global inputs (config + schema files) so a later unchanged run
        // can skip, and a future schema/config edit is detected as a change.
        for input in &global_inputs {
            cache.update(root, input);
        }
        // A cache that cannot be saved, such as one over the bound every later load refuses, is
        // said once; the run's verdict and the cache already there are unchanged
        // (REQ-hash-cache-007).
        if let Err(error) = cache.save(root) {
            eprintln!("warning: hash cache not saved: {error}");
        }
    }
    // The record phase reads through the same consistent view: its digests bind the recorded
    // snapshot to the exact bytes validation saw, which is what the next run's replay check
    // compares against the live tree. A file that changed mid-run therefore records the
    // validation-time hash, and the next run's replay mismatch re-validates it — the stale
    // direction is always re-checking, never a missed change.
    crate::util::end_consistent_reads();

    // --create-issues: create GitHub issues for specs with validation errors
    if create_issues && total_errors > history_errors.len() {
        create_drift_issues(root, &config, &all_errors, format);
    }
    all_errors.extend(history_errors);

    match format {
        Json => {
            let exit_code = compute_exit_code(
                total_errors,
                effective_warnings,
                strict,
                enforcement,
                &coverage,
                require_coverage,
            );
            let output = serde_json::json!({
                "passed": exit_code == 0,
                "errors": all_errors,
                "warnings": all_warnings,
                "suppressed_warnings": suppressed_warnings,
                "notices": all_notices,
                "stale": stale_entries,
                "specs_checked": total,
                // Machine consumers are exactly who cannot see the text
                // disclosure, and they are the ones acting on `passed` (#546).
                "skipped_links": coverage.skipped_links,
                // Same reason, one layer out (#723): a manifest that could not
                // be parsed was degraded rather than propagated because this
                // project stated its own `source_dirs`, and the machine
                // consumer acting on `passed` is exactly who cannot see the
                // text disclosure of it.
                "manifest_notices": coverage.manifest_notices,
            });
            println!("{}", serde_json::to_string_pretty(&output).unwrap());
            process::exit(exit_code);
        }
        Markdown => {
            let exit_code = compute_exit_code(
                total_errors,
                effective_warnings,
                strict,
                enforcement,
                &coverage,
                require_coverage,
            );
            // Staleness findings live in `stale_entries`, not `all_warnings`,
            // yet they drive `effective_warnings` and therefore the exit code.
            // Passing the bare list here made markdown and github exit 1 while
            // naming no finding — the exact contradiction this change exists to
            // remove, surviving in the two formats a human actually reads.
            let md_warnings = warnings_with_staleness(all_warnings.clone(), &stale_entries);
            print_check_markdown(
                total,
                passed,
                effective_warnings,
                total_errors,
                &all_errors,
                &md_warnings,
                &all_notices,
                &coverage,
                exit_code == 0,
            );
            print_suppressed_markdown(&suppressed_warnings);
            process::exit(exit_code);
        }
        Github => {
            let exit_code = compute_exit_code(
                total_errors,
                effective_warnings,
                strict,
                enforcement,
                &coverage,
                require_coverage,
            );
            let repo = github::detect_repo(root);
            let branch = comment::detect_branch(root);
            // Same merge as the markdown arm above. This is the PR-comment
            // renderer, so a staleness finding omitted here is the one a
            // reviewer is most likely to be shown the absence of.
            let gh_warnings = warnings_with_staleness(all_warnings.clone(), &stale_entries);
            let mut body = comment::render_check_comment(
                total,
                passed,
                effective_warnings,
                total_errors,
                &all_errors,
                &gh_warnings,
                &all_notices,
                &coverage,
                exit_code == 0,
                repo.as_deref(),
                branch.as_deref(),
            );
            append_suppressed_markdown(&mut body, &suppressed_warnings);
            print!("{body}");
            process::exit(exit_code);
        }
        Text => {
            if !suppressed_warnings.is_empty() {
                println!(
                    "{} {} warning(s) suppressed by explicit ignore rules",
                    "ℹ".cyan(),
                    suppressed_warnings.len()
                );
                for detail in &suppressed_warnings {
                    println!("  - {}", suppressed_warning_summary(detail));
                }
            }
            print_summary(total, passed, effective_warnings, total_errors);
            print_coverage_line(&coverage);
            exit_with_status(
                total_errors,
                effective_warnings,
                strict,
                enforcement,
                &coverage,
                require_coverage,
            );
        }
        // Table and Csv used to share the arm above, which prints only the
        // summary and the coverage line — making them aliases for "text minus
        // the findings". A consumer parsing the CSV of a run that exited 1 saw
        // no rows and concluded there was nothing wrong, while the exit code
        // said the opposite. The identities are the point of these formats.
        Table => {
            let warnings = warnings_with_staleness(all_warnings, &stale_entries);
            print_findings_table(&findings(&all_errors, &warnings, &all_notices));
            if !suppressed_warnings.is_empty() {
                println!(
                    "\n{} {} warning(s) suppressed by explicit ignore rules",
                    "ℹ".cyan(),
                    suppressed_warnings.len()
                );
                for detail in &suppressed_warnings {
                    println!("  - {}", suppressed_warning_summary(detail));
                }
            }
            print_summary(total, passed, effective_warnings, total_errors);
            print_coverage_line(&coverage);
            exit_with_status(
                total_errors,
                effective_warnings,
                strict,
                enforcement,
                &coverage,
                require_coverage,
            );
        }
        Csv => {
            // stdout is a machine protocol here: nothing but the header and one
            // row per finding may go to it. The human context still has to
            // reach a terminal, so it goes to stderr through the SAME renderers
            // every other format uses — a second hand-rolled coverage line is
            // how `csv: file coverage 100% (0/0)` once appeared beside
            // `table: 0/0 (no source files to measure)` on one tree.
            let warnings = warnings_with_staleness(all_warnings, &stale_entries);
            print_findings_csv(&findings(&all_errors, &warnings, &all_notices));
            if !suppressed_warnings.is_empty() {
                eprintln!(
                    "{} {} warning(s) suppressed by explicit ignore rules",
                    "ℹ".cyan(),
                    suppressed_warnings.len()
                );
                for detail in &suppressed_warnings {
                    eprintln!("  - {}", suppressed_warning_summary(detail));
                }
            }
            eprint_summary(total, passed, effective_warnings, total_errors);
            eprint_coverage_line(&coverage);
            // `exit_with_status` prints its gate message with `println!`, which
            // would put prose in the middle of the CSV. Same verdict, silent.
            process::exit(compute_exit_code(
                total_errors,
                effective_warnings,
                strict,
                enforcement,
                &coverage,
                require_coverage,
            ));
        }
    }
}

// ─── Auto-fix: add undocumented exports to spec ─────────────────────────

use crate::util::levenshtein;

/// Build "### Exported Functions"/"### Exported Types" subsection blocks for
/// auto-added export rows, omitting empty groups.
fn build_export_subsections(value_rows: &str, type_rows: &str) -> String {
    let mut block = String::new();
    if !value_rows.is_empty() {
        block.push_str(&format!(
            "\n\n### Exported Functions\n\n| Export | Description |\n|--------|-------------|\n{value_rows}"
        ));
    }
    if !type_rows.is_empty() {
        block.push_str(&format!(
            "\n\n### Exported Types\n\n| Type | Description |\n|------|-------------|\n{type_rows}"
        ));
    }
    block
}

/// Markdown row for one auto-added export. When the target table's column
/// count is known, the symbol goes in the first cell, the guidance text in the
/// last, and any middle cells get a `TODO` placeholder.
fn build_fix_row(
    name: &str,
    columns: Option<usize>,
    primary_lang: Option<types::Language>,
) -> String {
    const GUIDANCE: &str = "Document caller-visible behavior and constraints.";
    match columns {
        Some(n) if n > 2 => {
            let middle = "TODO | ".repeat(n - 2);
            format!("| `{name}` | {middle}{GUIDANCE} |")
        }
        Some(_) => format!("| `{name}` | {GUIDANCE} |"),
        None => match primary_lang {
            Some(types::Language::Swift)
            | Some(types::Language::Kotlin)
            | Some(types::Language::Java) => {
                format!("| `{name}` | Type or member kind | {GUIDANCE} |")
            }
            _ => format!("| `{name}` | {GUIDANCE} |"),
        },
    }
}

/// True when `line` is a markdown table row (or separator) such as `| a | b |`.
fn is_table_row(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.len() > 2 && trimmed.starts_with('|') && trimmed.ends_with('|')
}

/// One contiguous Markdown table in a Public API block, as `--fix` sees it.
struct FixTable<'a> {
    /// Byte offset (relative to the block) just past the table's last row.
    end: usize,
    /// Header cells, trimmed.
    header: Vec<&'a str>,
    /// True once the separator row below the header has been seen.
    past_separator: bool,
    /// True when a data row holds a symbol the parser reads as documented.
    documented: bool,
}

impl FixTable<'_> {
    /// First-column header `Name`, `Function`, `Export` or `Symbol`,
    /// singular or plural, ignoring case.
    fn has_export_header(&self) -> bool {
        let first = self.header.first().copied().unwrap_or_default();
        ["name", "function", "export", "symbol"].iter().any(|word| {
            first.eq_ignore_ascii_case(word)
                || first
                    .strip_suffix(['s', 'S'])
                    .is_some_and(|stem| stem.eq_ignore_ascii_case(word))
        })
    }

    /// A parameter or field table: a non-first column named `Type`, or a
    /// first column named `Parameter`, `Param`, `Argument` or `Field`.
    fn is_parameter_table(&self) -> bool {
        let first = self.header.first().copied().unwrap_or_default();
        self.header
            .iter()
            .skip(1)
            .any(|cell| cell.eq_ignore_ascii_case("type"))
            || ["parameter", "param", "argument", "field"]
                .iter()
                .any(|word| first.eq_ignore_ascii_case(word))
    }
}

/// True when `row` is a table separator such as `|---|:--:|`.
fn is_separator_row(row: &str) -> bool {
    row[1..row.len() - 1].split('|').all(|cell| {
        let cell = cell.trim();
        cell.contains('-') && cell.chars().all(|c| matches!(c, '-' | ':'))
    })
}

/// The one table of a Public API block that receives new export rows, as
/// (byte offset just past its last row, header column count) (#768,
/// REQ-cmd-check-017). Width and insertion point always come from this one
/// table. The target is the last table holding a documented export row;
/// otherwise the first table with an export-like first-column header that is
/// not a parameter or field table; otherwise the last table.
///
/// A table is a maximal run of consecutive table-row lines outside code.
/// Fences follow CommonMark: an opening run of three or more backticks or
/// tildes is closed only by a run of the same character at least as long,
/// so a ```` ```` ```` sample that itself contains a ``` block stays one
/// example. Four-space or tab indented lines are code too, so a pipe-shaped
/// line inside an example can neither set the width nor become the "last
/// row" of the table. Rows extend a table rather than following trailing
/// prose (#615).
///
/// Whether a row is documented is decided by `parser::get_spec_symbols`
/// itself, given the row and any `####` headings above it in the current
/// `###` subsection, so a class method sub-table the checker skips does not
/// count and the fixer and the checker agree on what is documented.
fn export_table(block: &str) -> Option<(usize, usize)> {
    let mut tables: Vec<FixTable> = Vec::new();
    let mut offset = 0;
    let mut fence: Option<(char, usize)> = None;
    let mut minor_headings = String::new();
    for line in block.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        // A line indented four or more spaces (or a tab) is content under CommonMark,
        // never a fence delimiter or a table row (#768): check indentation before the
        // fence state so `    ``` ` cannot open a phantom fence that hides the real table.
        if line.starts_with("    ") || line.starts_with('\t') {
            continue;
        }
        let trimmed = line.trim_start();
        let marker = ['`', '~'].into_iter().find_map(|c| {
            let run = trimmed.chars().take_while(|ch| *ch == c).count();
            (run >= 3).then_some((c, run))
        });
        match (fence, marker) {
            (Some((open_char, open_len)), Some((c, len)))
                if c == open_char && len >= open_len && trimmed[len..].trim().is_empty() =>
            {
                fence = None;
                continue;
            }
            (Some(_), _) => continue,
            (None, Some(open)) => {
                fence = Some(open);
                continue;
            }
            (None, None) => {}
        }
        if line.starts_with("### ") {
            minor_headings.clear();
        } else if line.starts_with("####") {
            minor_headings.push_str(line.trim_end());
            minor_headings.push('\n');
        }
        let row = line.trim();
        if !is_table_row(row) {
            continue;
        }
        match tables.last_mut().filter(|table| table.end == start) {
            Some(table) => {
                table.end = offset;
                if !table.past_separator {
                    table.past_separator = is_separator_row(row);
                } else if !table.documented {
                    let probe = format!(
                        "## Public API\n\n{minor_headings}{}\n",
                        line.trim_end_matches(['\r', '\n'])
                    );
                    table.documented = !parser::get_spec_symbols(&probe).is_empty();
                }
            }
            None => tables.push(FixTable {
                end: offset,
                header: row[1..row.len() - 1].split('|').map(str::trim).collect(),
                past_separator: false,
                documented: false,
            }),
        }
    }
    tables
        .iter()
        .rev()
        .find(|table| table.documented)
        .or_else(|| {
            tables
                .iter()
                .find(|table| table.has_export_header() && !table.is_parameter_table())
        })
        .or_else(|| tables.last())
        .map(|table| (table.end, table.header.len()))
}

/// Normalize near-miss export headers within ## Public API.
/// E.g., "### Exportd Functions" → "### Exported Functions"
/// Uses Levenshtein distance ≤ 2 against a canonical list to catch typos,
/// singular/plural mismatches, and uncommon variations.
/// Returns true if the content was modified.
fn fix_near_miss_headers(content: &mut String) -> bool {
    use regex::Regex;
    let re = Regex::new(r"(?m)^(### )(.+)$").unwrap();

    // Find the Public API section bounds
    let api_start = match content.find("## Public API") {
        Some(pos) => pos,
        None => return false,
    };
    let after = &content[api_start..];
    let api_end = after[1..]
        .find("\n## ")
        .map(|p| api_start + 1 + p)
        .unwrap_or(content.len());

    let original_section = content[api_start..api_end].to_string();
    // Scan a fence-blanked copy so quoted `###` headings are not renamed.
    // Keep the original as the replacement buffer: writing the blanked copy
    // back would space-wipe every fenced example in the section.
    let api_section = crate::parser::blank_fenced_code(&original_section);
    let mut modified = false;

    // Canonical export subsection names. Levenshtein distance ≤ 2 triggers a rename.
    let canonicals: &[&str] = &[
        "Exported Functions",
        "Exported Types",
        "Exported Classes",
        "Exported Constants",
        "Exported Components",
        "Exported Hooks",
        "Exported Interfaces",
        "Exported Enums",
    ];

    let mut replacements: Vec<(usize, usize, String)> = Vec::new();
    for cap in re.captures_iter(&api_section) {
        let header_text = cap.get(2).unwrap().as_str();
        let lower = header_text.to_ascii_lowercase();

        // Skip headers that already pass is_export_header
        if crate::parser::is_export_header(&format!("### {header_text}")) {
            continue;
        }

        // Find closest canonical by edit distance; fix if within 2 edits
        let new_header = if let Some((&canonical, _)) = canonicals
            .iter()
            .map(|c| (c, levenshtein(&lower, &c.to_ascii_lowercase())))
            .min_by_key(|(_, d)| *d)
            .filter(|(_, d)| *d > 0 && *d <= 2)
        {
            Some(format!("### {canonical}"))
        } else if [
            "functions",
            "methods",
            "types",
            "classes",
            "constants",
            "components",
            "hooks",
            "interfaces",
            "enums",
            "structs",
            "traits",
            "protocols",
        ]
        .contains(&lower.trim())
        {
            // Bare API-kind headings ("### Functions", "### Methods", …)
            // describe export tables but fail is_export_header, so their rows
            // are informational-only and --fix would append a duplicate export
            // table for the same symbols. Promote them to "### Exported <Kind>".
            Some(format!("### Exported {}", header_text.trim()))
        } else {
            None
        };
        if let Some(new) = new_header {
            let whole = cap.get(0).unwrap();
            replacements.push((whole.start(), whole.end(), new));
            modified = true;
        }
    }

    if modified {
        let mut new_section = original_section;
        for (start, end, new) in replacements.into_iter().rev() {
            new_section.replace_range(start..end, &new);
        }
        content.replace_range(api_start..api_end, &new_section);
    }

    modified
}

/// Rename near-miss `## Required Section` headings in the spec body.
/// Uses the same Levenshtein ≤ 2 approach as export-subsection fixing,
/// applied to the top-level required sections from config.
/// Returns true if the content was modified.
fn fix_near_miss_required_headers(content: &mut String, required_sections: &[String]) -> bool {
    let near_misses = crate::parser::get_near_miss_sections(content, required_sections);
    if near_misses.is_empty() {
        return false;
    }
    let mut modified = false;
    for (canonical, found) in &near_misses {
        let old = format!("## {found}");
        let new = format!("## {canonical}");
        if content.contains(&old) {
            *content = content.replacen(&old, &new, 1);
            modified = true;
        }
    }
    modified
}

/// What `--fix` actually did, including what it could not do.
struct AutoFixOutcome {
    fixed: usize,
    /// Specs `--fix` was asked to repair and could not. Never empty silently:
    /// a mutation request that failed must not be reported as success.
    failures: Vec<String>,
}

/// `text_output` is whether the run prints text. Each spec's progress line goes to stdout for
/// text and to stderr for every other format, so a machine format's stdout stays the one
/// document it promises (#475).
fn auto_fix_specs(
    root: &Path,
    spec_files: &[PathBuf],
    config: &types::SpecSyncConfig,
    dry_run: bool,
    text_output: bool,
) -> AutoFixOutcome {
    use crate::exports::get_exported_symbols_full;
    use crate::parser::{get_all_api_table_symbols, get_spec_symbols, parse_frontmatter};

    let mut fixed_count = 0;
    let mut failures: Vec<String> = Vec::new();
    let sub_re = regex::Regex::new(r"(?m)^### ").unwrap();
    let report = |line: String| {
        if text_output {
            println!("{line}");
        } else {
            eprintln!("{line}");
        }
    };

    for spec_file in spec_files {
        let content = match crate::util::read_project_string(
            root,
            spec_file,
            crate::util::MAX_SPEC_FILE_BYTES,
        ) {
            Ok(c) => c.replace("\r\n", "\n"),
            Err(error) => {
                // `--fix` is a mutation request. A spec it could not even read
                // is one it definitely did not fix, and skipping silently
                // reported success for work that never happened (#549).
                failures.push(format!(
                    "{}: could not be read, so it was not fixed: {error}",
                    spec_file.strip_prefix(root).unwrap_or(spec_file).display()
                ));
                continue;
            }
        };

        let mut content = content;
        let required_headers =
            fix_near_miss_required_headers(&mut content, &config.required_sections);
        let export_headers = fix_near_miss_headers(&mut content);
        if required_headers || export_headers {
            let rel = spec_file.strip_prefix(root).unwrap_or(spec_file).display();
            if !dry_run
                && let Err(error) =
                    crate::util::write_project_file(root, spec_file, content.as_bytes())
            {
                failures.push(format!(
                    "{rel}: could not write the repaired headers: {error}"
                ));
                continue;
            }
            let verb = if dry_run { "would rename" } else { "renamed" };
            if required_headers {
                report(format!(
                    "  {} {rel}: {verb} near-miss required section header(s) to canonical form",
                    "✓".green()
                ));
            }
            if export_headers {
                report(format!(
                    "  {} {rel}: {verb} near-miss export header(s) to canonical form",
                    "✓".green()
                ));
            }
        }

        let parsed = match parse_frontmatter(&content) {
            Some(p) => p,
            None => continue,
        };

        if parsed.frontmatter.files.is_empty() {
            continue;
        }

        // Collect all exports from source files
        let mut all_exports: Vec<String> = Vec::new();
        for file in &parsed.frontmatter.files {
            // Never read (or --fix persist) exports from a `files:` entry that
            // escapes the project root — it would write arbitrary host-file
            // identifiers into the spec. `check` reports such entries as errors.
            if !crate::validator::source_within_root(root, file) {
                continue;
            }
            let full_path = root.join(file);
            all_exports.extend(get_exported_symbols_full(
                root,
                &full_path,
                config.export_level,
                config.parse_mode,
            ));
        }
        let mut seen = std::collections::HashSet::new();
        all_exports.retain(|s| seen.insert(s.clone()));

        // Find which exports are already documented — in recognized export
        // tables AND in any other table within ## Public API. A symbol that a
        // human already documented under an informational heading must not be
        // appended a second time.
        let mut documented: std::collections::HashSet<String> =
            get_spec_symbols(&parsed.body).into_iter().collect();
        documented.extend(get_all_api_table_symbols(&parsed.body));

        let undocumented: Vec<&str> = all_exports
            .iter()
            .filter(|s| !documented.contains(s.as_str()))
            .map(|s| s.as_str())
            .collect();

        if undocumented.is_empty() {
            continue;
        }

        // Detect primary language for context-aware row format
        let primary_lang = parsed
            .frontmatter
            .files
            .iter()
            .filter_map(|f| {
                std::path::Path::new(f)
                    .extension()
                    .and_then(|e| e.to_str())
                    .and_then(types::Language::from_extension)
            })
            .next();

        // Classify undocumented exports as types vs functions/values so new
        // rows land in the matching table — functions must not be appended to
        // an "Exported Types" table.
        let mut type_names: std::collections::HashSet<String> = std::collections::HashSet::new();
        for file in &parsed.frontmatter.files {
            if !crate::validator::source_within_root(root, file) {
                continue;
            }
            let full_path = root.join(file);
            type_names.extend(get_exported_symbols_full(
                root,
                &full_path,
                types::ExportLevel::Type,
                config.parse_mode,
            ));
        }
        let (type_syms, value_syms): (Vec<&str>, Vec<&str>) = undocumented
            .iter()
            .copied()
            .partition(|s| type_names.contains(*s));

        let build_rows = |syms: &[&str], columns: Option<usize>| -> String {
            syms.iter()
                .map(|name| build_fix_row(name, columns, primary_lang))
                .collect::<Vec<_>>()
                .join("\n")
        };

        // Find insertion points: type exports go to the last "… Types" export
        // subsection within ## Public API, everything else to the last
        // "… Functions"/"… Methods" subsection (falling back to the last
        // recognized export subsection), so new rows land where
        // get_spec_symbols will find them. Inserting at the end of the whole
        // section causes duplicates when non-export subsections
        // (e.g. ### API Endpoints) come after the export table.
        let mut new_content = content.clone();
        if let Some(api_start) = content.find("## Public API") {
            let after = &content[api_start..];
            let api_end = after[1..]
                .find("\n## ")
                .map(|p| api_start + 1 + p)
                .unwrap_or(content.len());
            let api_section = &content[api_start..api_end];
            let api_section_for_headers = crate::parser::blank_fenced_code(api_section);

            // Collect start offsets (relative to api_section) of every ### subsection
            // outside fenced examples. A fenced `### Exported Functions` is quoted
            // text, not an insertion target (#768.3).
            let sub_positions: Vec<usize> = sub_re
                .find_iter(&api_section_for_headers)
                .map(|m| m.start())
                .collect();

            // Recognized export subsections: (lowercased header, absolute start, absolute end)
            let export_subs: Vec<(String, usize, usize)> = sub_positions
                .iter()
                .enumerate()
                .filter_map(|(i, &rel_pos)| {
                    let header_line = api_section[rel_pos..].lines().next().unwrap_or("");
                    if crate::parser::is_export_header(header_line) {
                        let rel_end = sub_positions
                            .get(i + 1)
                            .copied()
                            .unwrap_or(api_section.len());
                        Some((
                            header_line.to_ascii_lowercase(),
                            api_start + rel_pos,
                            api_start + rel_end,
                        ))
                    } else {
                        None
                    }
                })
                .collect();

            if !export_subs.is_empty() {
                let type_target = export_subs
                    .iter()
                    .rposition(|(header, _, _)| header.contains("type"));
                let value_target = export_subs
                    .iter()
                    .rposition(|(header, _, _)| {
                        header.contains("function") || header.contains("method")
                    })
                    .or_else(|| {
                        // No functions table — use the last export subsection
                        // that is not the types table
                        export_subs
                            .iter()
                            .enumerate()
                            .rev()
                            .find(|(i, _)| Some(*i) != type_target)
                            .map(|(i, _)| i)
                    })
                    .unwrap_or(export_subs.len() - 1);
                let type_target = type_target.unwrap_or(value_target);

                // Group symbols per target subsection (a group may be empty)
                let mut syms_by_target: std::collections::BTreeMap<usize, Vec<&str>> =
                    std::collections::BTreeMap::new();
                for sym in &value_syms {
                    syms_by_target.entry(value_target).or_default().push(sym);
                }
                for sym in &type_syms {
                    syms_by_target.entry(type_target).or_default().push(sym);
                }

                // Apply insertions in descending offset order so earlier
                // offsets remain valid as the content grows
                for (&target, syms) in syms_by_target.iter().rev() {
                    let (_, start, end) = export_subs[target];
                    let block = &content[start..end];
                    let table = export_table(block);
                    let columns = table.map(|(_, columns)| columns);
                    let rows = build_rows(syms, columns);
                    // Extend the subsection's table; only fall back to the
                    // subsection end when it has no table yet.
                    let insert_at = table.map_or(end, |(p, _)| start + p);
                    new_content = format!(
                        "{}\n{}\n{}",
                        new_content[..insert_at].trim_end(),
                        rows,
                        &new_content[insert_at..]
                    );
                }
            } else if sub_positions.is_empty() {
                // No ### subsections — flat table (possibly under a bold
                // `**Functions**` label) or empty body. Extend the existing
                // table when there is one; otherwise insert at section end.
                let table = export_table(api_section);
                let rows = build_rows(&undocumented, table.map(|(_, columns)| columns));
                let insert_at = table.map_or(api_end, |(p, _)| api_start + p);
                new_content = format!(
                    "{}\n{}\n{}",
                    content[..insert_at].trim_end(),
                    rows,
                    &content[insert_at..]
                );
            } else {
                // Has subsections but none are recognized export headers;
                // create new export subsections at the top of the section
                let api_header_end =
                    api_start + api_section.find('\n').unwrap_or(api_section.len());
                let header_block = build_export_subsections(
                    &build_rows(&value_syms, Some(2)),
                    &build_rows(&type_syms, Some(2)),
                );
                new_content = format!(
                    "{}{}{}",
                    &content[..api_header_end],
                    header_block,
                    &content[api_header_end..]
                );
            }
        } else {
            // No Public API section — append one
            let section = format!(
                "\n## Public API{}\n",
                build_export_subsections(
                    &build_rows(&value_syms, Some(2)),
                    &build_rows(&type_syms, Some(2)),
                )
            );
            new_content.push_str(&section);
        }

        if dry_run {
            fixed_count += 1;
            let rel = spec_file.strip_prefix(root).unwrap_or(spec_file).display();
            report(format!(
                "  {} {rel}: would add {} export(s)",
                "✓".green(),
                undocumented.len()
            ));
        } else {
            let rel = spec_file.strip_prefix(root).unwrap_or(spec_file).display();
            match crate::util::write_project_file(root, spec_file, new_content.as_bytes()) {
                Ok(()) => {
                    fixed_count += 1;
                    report(format!(
                        "  {} {rel}: added {} export(s)",
                        "✓".green(),
                        undocumented.len()
                    ));
                }
                // The one outcome `--fix` must never hide. Discarding this error
                // meant a read-only spec produced exit 0 and a clean report,
                // while the identical writable spec reported `added 1
                // export(s)` — the user asked for a mutation and was told
                // everything was fine (#549).
                Err(error) => failures.push(format!(
                    "{rel}: could not be written, so the fix was not applied: {error}"
                )),
            }
        }
    }

    AutoFixOutcome {
        fixed: fixed_count,
        failures,
    }
}
