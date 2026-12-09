// Integration test suite for specsync
#[path = "integration/helpers.rs"]
pub mod helpers;

#[path = "integration/check.rs"]
mod check;

#[path = "integration/closed_stdout.rs"]
mod closed_stdout;

#[path = "integration/fix.rs"]
mod fix;

#[path = "integration/commands.rs"]
mod commands;

#[path = "integration/languages.rs"]
mod languages;

#[path = "integration/mcp.rs"]
mod mcp;

#[path = "integration/config.rs"]
mod config;

#[path = "integration/change.rs"]
mod change;

#[path = "integration/comment.rs"]
mod comment;

#[path = "integration/coverage_unmeasured.rs"]
mod coverage_unmeasured;

#[path = "integration/coverage_phantom_module.rs"]
mod coverage_phantom_module;

#[path = "integration/staleness_unmeasurable.rs"]
mod staleness_unmeasurable;

#[path = "integration/finding_identity_parity.rs"]
mod finding_identity_parity;

#[path = "integration/regression_w1.rs"]
mod regression_w1;

#[path = "integration/watch.rs"]
mod watch;

#[path = "integration/quickstart.rs"]
mod quickstart;

#[path = "integration/documented_workflows.rs"]
mod documented_workflows;

#[path = "integration/generated_output_has_no_dashes.rs"]
mod generated_output_has_no_dashes;

#[path = "integration/parallel_module_merge.rs"]
mod parallel_module_merge;

#[path = "integration/relayed_decision.rs"]
mod relayed_decision;

/// Guard against silently-orphaned integration test files (issue #585).
///
/// `tests/integration/regression_w1.rs` sat on disk for months with 20 tests and
/// no `#[path]` entry here. It never compiled, so it never failed, so the suite
/// read as green. An unregistered file is indistinguishable from a passing one.
///
/// This asserts every `.rs` file in `tests/integration/` is declared in this
/// file. It lives inline in the harness root rather than in its own module so
/// that it cannot itself become the orphan it is meant to detect.
#[test]
fn every_integration_test_file_is_registered() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let harness_root = manifest_dir.join("tests/integration.rs");
    let module_dir = manifest_dir.join("tests/integration");

    let source = std::fs::read_to_string(&harness_root)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", harness_root.display()));

    // Collect the file names named by `#[path = "integration/<name>.rs"]`.
    let mut registered: Vec<String> = source
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            let rest = line.strip_prefix("#[path = \"integration/")?;
            let name = rest.strip_suffix(".rs\"]")?;
            Some(format!("{name}.rs"))
        })
        .collect();
    registered.sort();

    let mut on_disk: Vec<String> = std::fs::read_dir(&module_dir)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", module_dir.display()))
        .filter_map(|entry| {
            let name = entry.ok()?.file_name().to_string_lossy().into_owned();
            name.ends_with(".rs").then_some(name)
        })
        .collect();
    on_disk.sort();

    let orphaned: Vec<&String> = on_disk.iter().filter(|f| !registered.contains(f)).collect();
    assert!(
        orphaned.is_empty(),
        "{} test file(s) in tests/integration/ are not registered in tests/integration.rs \
         and therefore never compile and never run: {orphaned:?}. \
         Add `#[path = \"integration/<name>.rs\"] mod <name>;` for each.",
        orphaned.len()
    );

    let dangling: Vec<&String> = registered.iter().filter(|f| !on_disk.contains(f)).collect();
    assert!(
        dangling.is_empty(),
        "tests/integration.rs registers file(s) that do not exist: {dangling:?}"
    );
}

#[path = "integration/subdirectory_check_commit.rs"]
mod subdirectory_check_commit;

#[path = "integration/archived_upstream.rs"]
mod archived_upstream;

#[path = "integration/doctor.rs"]
mod doctor;

#[path = "integration/spec_history.rs"]
mod spec_history;
#[path = "integration/vanished_requirements.rs"]
mod vanished_requirements;

#[path = "integration/terminal_evidence_isolation.rs"]
mod terminal_evidence_isolation;

#[cfg(unix)]
#[path = "integration/project_links.rs"]
mod project_links;

#[cfg(unix)]
#[path = "integration/project_reads.rs"]
mod project_reads;

#[cfg(unix)]
#[path = "integration/project_writes.rs"]
mod project_writes;

#[path = "integration/committed_approvals.rs"]
mod committed_approvals;

#[path = "integration/approve_dry_run.rs"]
mod approve_dry_run;

#[path = "integration/repository_inputs.rs"]
mod repository_inputs;

#[path = "integration/hardening_641.rs"]
mod hardening_641;

#[path = "integration/ship_status_reopen_and_resume.rs"]
mod ship_status_reopen_and_resume;

#[path = "integration/ship_status_archive_order.rs"]
mod ship_status_archive_order;

#[path = "integration/git_environments.rs"]
mod git_environments;
#[path = "integration/rebase_stale_delta.rs"]
mod rebase_stale_delta;

#[path = "integration/stale_input_refusals.rs"]
mod stale_input_refusals;

#[path = "integration/check_scaling.rs"]
mod check_scaling;
