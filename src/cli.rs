use clap::{Parser, Subcommand};
use std::path::PathBuf;

use crate::types;

#[derive(Parser)]
#[command(
    name = "specsync",
    about = "Bidirectional spec-to-code validation — language-agnostic, blazing fast",
    version
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,

    /// Treat warnings as errors
    #[arg(long, global = true)]
    pub strict: bool,

    /// Fail if file coverage percent is below this threshold
    #[arg(long, value_name = "N", global = true)]
    pub require_coverage: Option<usize>,

    /// Project root directory (default: cwd)
    #[arg(long, global = true)]
    pub root: Option<PathBuf>,

    /// Output format: text, json, markdown, github, table, or csv
    #[arg(long, value_enum, global = true, default_value = "text")]
    pub format: types::OutputFormat,

    /// Output results as JSON (shorthand for --format json)
    #[arg(long, global = true)]
    pub json: bool,

    /// Enforcement mode: strict (default, exit 1 on errors), enforce-new (block unspecced files), warn (exit 0).
    /// Overrides the `enforcement` field in .specsync/config.toml.
    #[arg(long, value_name = "MODE", global = true)]
    pub enforcement: Option<types::EnforcementMode>,

    /// Exclude specs with these statuses (comma-separated, e.g. "deprecated,archived")
    #[arg(long, value_name = "STATUSES", global = true, value_delimiter = ',')]
    pub exclude_status: Vec<String>,

    /// Only include specs with these statuses (comma-separated, e.g. "active,stable")
    #[arg(long, value_name = "STATUSES", global = true, value_delimiter = ',')]
    pub only_status: Vec<String>,
}

#[derive(Subcommand)]
pub enum Command {
    /// Validate all specs against source code (default)
    Check {
        /// Auto-add undocumented exports to spec Public API tables
        #[arg(long)]
        fix: bool,
        /// Preview --fix changes without writing files
        #[arg(long)]
        dry_run: bool,
        /// Create .bak backup files before --fix modifies specs
        #[arg(long)]
        backup: bool,
        /// Skip hash cache and re-validate all specs
        #[arg(long, visible_alias = "no-cache")]
        force: bool,
        /// Create GitHub issues for specs with validation errors
        #[arg(long)]
        create_issues: bool,
        /// Show per-category score breakdown explaining why each spec lost points
        #[arg(long)]
        explain: bool,
        /// Include git-based staleness warnings (specs behind source by N+ commits)
        #[arg(long)]
        stale: Option<Option<usize>>,
        /// Repeatable module filter. Same matching as positional SPEC.
        /// Recorded by `change check` as `specsync check --spec <name>`.
        #[arg(long = "spec", value_name = "NAME")]
        spec: Vec<String>,
        /// Spec filters — validates all if omitted. Matches by: module name (e.g. "cli"),
        /// filename stem ("cli.spec"), relative path ("specs/cli/cli.spec.md"), or absolute path.
        #[arg(value_name = "SPEC")]
        specs: Vec<String>,
    },
    /// Show file and module coverage report
    Coverage,
    /// Scaffold spec files for unspecced modules
    Generate {
        /// Generate specs for all unspecced modules (default behavior, made explicit)
        #[arg(long)]
        uncovered: bool,
        /// Generate specs only for these specific modules (space or comma-separated list).
        /// Skips modules that already have specs. Ignores modules not found in coverage report.
        #[arg(long, value_name = "MODULE", num_args(1..))]
        batch: Vec<String>,
    },
    /// Create .specsync/config.toml and initialize the verified SDD layout
    Init {
        /// Repair a partially-initialized project: restore missing .specsync
        /// support files (version stamp, .gitignore, sdd.json, directories)
        /// without touching the existing config
        #[arg(long)]
        repair: bool,
    },
    /// Score spec quality (0-100) with letter grades and improvement suggestions
    Score {
        /// Show detailed per-category breakdown explaining exactly why each spec lost points
        #[arg(long)]
        explain: bool,
        /// Fail when any selected spec scores below this threshold (0-100).
        /// `--strict` implies 80 when this flag is omitted (inclusive: 80 passes).
        /// A `files:` directory is scored 0, so it fails this floor (#573).
        #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(0..=100))]
        min_score: Option<u32>,
        /// Score all specs (default when no filters provided; enables batch summary stats)
        #[arg(long)]
        all: bool,
        /// Spec filters — scores all if omitted. Matches by: module name (e.g. "cli"),
        /// filename stem ("cli.spec"), relative path ("specs/cli/cli.spec.md"), or absolute path.
        #[arg(value_name = "SPEC")]
        specs: Vec<String>,
    },
    /// Watch spec and source files, re-running check on changes
    Watch,
    /// Run as an MCP (Model Context Protocol) server, or manage the tools lock
    Mcp {
        /// Expose mutating MCP tools, confined to the configured project root (ignored for lock/diff)
        #[arg(long)]
        allow_write: bool,
        #[command(subcommand)]
        action: Option<McpAction>,
    },
    /// Scaffold a new spec with required companion files and optional design.md
    AddSpec {
        /// Module name for the new spec
        name: String,
    },
    /// Scaffold a new module spec with companion files, auto-detect source files, and register in registry
    Scaffold {
        /// Module name for the new spec
        name: String,
        /// Target directory for spec output (default: specs dir from config)
        #[arg(long)]
        dir: Option<PathBuf>,
        /// Custom template directory containing spec.md, tasks.md, context.md, requirements.md
        #[arg(long)]
        template: Option<PathBuf>,
    },
    /// Generate a specsync-registry.toml for cross-project references
    InitRegistry {
        /// Project name for the registry
        #[arg(long)]
        name: Option<String>,
    },
    /// Resolve cross-project spec references in depends_on
    Resolve {
        /// Fetch remote specsync-registry.toml files from GitHub to verify
        /// cross-project references actually exist. Off by default — no
        /// network calls without this flag.
        #[arg(long)]
        remote: bool,
        /// Deep-verify remote spec content: fetch actual spec files, check
        /// exports still exist, validate bidirectional dependencies, and
        /// detect drift. Implies --remote. Exit 1 if drift is detected.
        #[arg(long)]
        verify: bool,
        /// Cache TTL in seconds for remote spec content (default: 3600 = 1 hour)
        #[arg(long, default_value = "3600")]
        cache_ttl: u64,
    },
    /// Show export changes since last commit (useful for CI/PR comments)
    Diff {
        /// Git ref to compare against (default: auto-detect the PR base from
        /// GITHUB_BASE_REF in GitHub Actions pull_request* events, else HEAD).
        /// An explicit value always wins over environment auto-detection.
        #[arg(long)]
        base: Option<String>,
    },
    /// Manage agent instruction files and git hooks for spec awareness
    Hooks {
        #[command(subcommand)]
        action: HooksAction,
    },
    /// Manage native skill/slash-command files for AI coding tools (Claude Code, Cursor, Codex, Gemini CLI)
    Agents {
        #[command(subcommand)]
        action: AgentsAction,
    },
    /// Compact changelog entries in spec files to prevent unbounded growth
    Compact {
        /// Keep the last N changelog entries (default: 10)
        #[arg(long, default_value = "10")]
        keep: usize,
        /// Show what would be compacted without writing files
        #[arg(long)]
        dry_run: bool,
    },
    /// Archive completed tasks from companion tasks.md files
    ArchiveTasks {
        /// Show what would be archived without writing files
        #[arg(long)]
        dry_run: bool,
    },
    /// View a spec filtered by role (dev, qa, product, agent)
    View {
        /// Role to filter by: dev, qa, product, agent
        #[arg(long)]
        role: String,
        /// Specific spec module to view (shows all if omitted)
        #[arg(long)]
        spec: Option<String>,
    },
    /// Auto-resolve git merge conflicts in spec files
    Merge {
        /// Show what would be resolved without writing files
        #[arg(long)]
        dry_run: bool,
        /// Scan all spec files for conflict markers (not just git-reported)
        #[arg(long)]
        all: bool,
        /// Register this clone's git merge driver and attribute rules
        #[arg(long, conflicts_with_all = ["dry_run", "all"])]
        install: bool,
    },
    /// Print a module's Change Log: its frozen table, then one row per history fragment
    History {
        /// The spec module whose history to print
        module: String,
    },
    /// Report every problem in the change records with its fix; `--fix` applies the safe ones
    Doctor {
        /// Apply the safe fixes, and every late close named with --close-late
        #[arg(long)]
        fix: bool,
        /// With --fix, report what would be done and write nothing
        #[arg(long, requires = "fix")]
        dry_run: bool,
        /// Close this merged but never archived change late (repeatable), or `all` for every
        /// eligible one; needs --fix, --actor and --reason
        #[arg(long = "close-late", value_name = "ID|all", requires_all = ["fix", "actor", "reason"])]
        close_late: Vec<String>,
        /// The person deciding the late close; recorded as a claim, not proof
        #[arg(long)]
        actor: Option<String>,
        /// Why the change is closed late; kept in its late-close record
        #[arg(long)]
        reason: Option<String>,
    },
    /// Three-way merge one contract. Git's merge driver calls this as
    /// `specsync merge-file %O %A %B %P` and reads the exit status.
    MergeFile {
        /// Common ancestor (`%O`)
        ancestor: std::path::PathBuf,
        /// Current side, also the file the result is written to (`%A`)
        current: std::path::PathBuf,
        /// The other side (`%B`)
        other: std::path::PathBuf,
        /// Pathname git passes as `%P`
        pathname: Option<String>,
    },
    /// Verify GitHub issue references in spec frontmatter
    Issues {
        /// Create issues for specs with drift/validation errors
        #[arg(long)]
        create: bool,
    },
    /// Quick-create a minimal spec for a module (auto-detects source files)
    New {
        /// Module name for the new spec.
        /// Rules: 1-64 chars — letters, digits, `-`, `_`, `.`; must start with a
        /// letter or digit; no spaces, path separators, or reserved names
        /// (`change`, `specs`, Windows device names like `con`).
        name: String,
        /// Also create required companions (requirements.md, tasks.md, context.md, testing.md)
        /// and optional design.md when design artifacts are enabled
        #[arg(long)]
        full: bool,
    },
    /// Interactive wizard for creating new specs step by step
    Wizard,
    /// Validate cross-module dependency graph (cycles, missing deps, undeclared imports)
    Deps {
        /// Output dependency graph as Mermaid diagram
        #[arg(long)]
        mermaid: bool,
        /// Output dependency graph as Graphviz DOT format
        #[arg(long)]
        dot: bool,
    },
    /// Import specs from external systems (GitHub Issues, Jira, Confluence)
    Import {
        /// Import source: github, jira, or confluence (required unless --all-issues or --from-dir)
        #[arg(value_name = "SOURCE")]
        source: Option<String>,
        /// Issue number, key, or page ID to import (e.g., 42, PROJ-123, or 98765)
        /// Required unless --all-issues or --from-dir is set.
        #[arg(value_name = "ID")]
        id: Option<String>,
        /// GitHub repo (owner/repo) — only for GitHub source; auto-detected if omitted
        #[arg(long)]
        repo: Option<String>,
        /// Import all open GitHub issues as spec drafts (batch mode)
        #[arg(long)]
        all_issues: bool,
        /// Filter issues by label when using --all-issues
        #[arg(long, value_name = "LABEL")]
        label: Option<String>,
        /// Bulk import all markdown files from a directory as spec drafts
        #[arg(long, value_name = "PATH")]
        from_dir: Option<PathBuf>,
    },
    /// Detect specs that have drifted from their source files (git-based)
    Stale {
        /// Flag specs whose source files have N+ commits since the spec was last updated
        #[arg(long, default_value = "5")]
        threshold: usize,
    },
    /// Per-module coverage report with stale and incomplete detection
    Report {
        /// Flag modules whose specs are N+ commits behind their source files
        #[arg(long, default_value = "5")]
        stale_threshold: usize,
    },
    /// Post a spec-sync check summary as a PR comment (or print for piping)
    Comment {
        /// Pull request number to comment on (omit to just print the comment body)
        #[arg(long)]
        pr: Option<u64>,
        /// Git ref to compare against for diff-aware suggestions (default: main)
        #[arg(long, default_value = "main")]
        base: String,
    },
    /// List active validation rules (built-in and custom)
    Rules,
    /// Generate a changelog of spec changes between two git refs
    Changelog {
        /// Git ref range (e.g., v0.1..v0.2, HEAD~5..HEAD)
        #[arg(value_name = "RANGE")]
        range: String,
    },
    /// Regenerate the hash cache for all specs (useful after git pull or manual edits)
    Rehash,
    /// Migrate a spec-sync project from v3.x to v4.0.0, or backfill a 5.0.1-era change ledger
    Migrate {
        /// Source schema family to migrate from (`5.0` backfills 5.0.1-era reopening digests)
        #[arg(value_name = "FROM", value_parser = ["5.0"])]
        from: Option<String>,
        /// Preview migration without writing any files
        #[arg(long)]
        dry_run: bool,
        /// Skip backup creation (not recommended)
        #[arg(long)]
        no_backup: bool,
    },
    /// Manage spec lifecycle statuses (promote, demote, set, status)
    Lifecycle {
        #[command(subcommand)]
        action: LifecycleAction,
    },
    /// Manage verified spec-driven development change workspaces
    Change {
        #[command(subcommand)]
        action: ChangeAction,
    },
}

#[derive(Subcommand)]
pub enum ChangeAction {
    /// Create a draft change and return the deterministic interview
    New {
        /// Plain-language description of the intended change
        description: String,
        /// Change type: feature, bug-fix, refactor, migration, documentation, operations
        #[arg(long, default_value = "feature")]
        kind: String,
        /// Affected canonical spec module (repeatable)
        #[arg(long = "spec")]
        specs: Vec<String>,
        /// Affected repository path or prefix (repeatable)
        #[arg(long = "path")]
        paths: Vec<String>,
        /// Optional artifact to add to the adaptive selection (repeatable)
        #[arg(long = "artifact")]
        artifacts: Vec<String>,
        /// Declare that canonical specs do not change
        #[arg(long)]
        no_spec_change: bool,
        /// Required explanation when --no-spec-change is used
        #[arg(long)]
        rationale: Option<String>,
    },
    /// Answer one deterministic interview question
    Answer {
        /// Change ID
        id: String,
        /// Stable question ID returned by `change new` or `change show`
        question: String,
        /// Answer text; comma-separated values are accepted for list questions
        answer: String,
    },
    /// Declare deterministic ordering between active changes
    Depend {
        /// Change that owns the dependency
        id: String,
        /// Change ID that must be ordered first
        on: String,
    },
    /// Adopt one exact predecessor path/module obligation before definition approval
    Supersede {
        /// Change that will provide the semantic successor
        id: String,
        /// Accepted predecessor change ID
        predecessor: String,
        /// Exact portable predecessor input path
        #[arg(long)]
        path: String,
        /// Canonical owner module for this obligation
        #[arg(long = "spec")]
        module: String,
        /// Full `specsync.acceptance-entry.v1` predecessor digest
        #[arg(long)]
        digest: String,
    },
    /// Request explicitly unproven historical receipt reconciliation; requires fresh scope approval
    ReconcileHistory {
        /// Unaccepted workflow-v2 successor with exact supersedes obligations
        id: String,
        /// Actor requesting the separately approved historical scope
        #[arg(long)]
        actor: String,
        /// Why a historical acknowledgement is needed
        #[arg(long)]
        reason: String,
    },
    /// List active changes
    List {
        /// Stop after this many seconds, report the phase and how to resume, and exit 124
        /// (default: `SPECSYNC_TIMEOUT`, else no limit)
        #[arg(long, value_name = "SECS")]
        timeout: Option<u64>,
    },
    /// Show one change, its gate health, and next questions
    Show {
        /// Change ID
        id: String,
        /// Stop after this many seconds, report the phase and how to resume, and exit 124
        /// (default: `SPECSYNC_TIMEOUT`, else no limit)
        #[arg(long, value_name = "SECS")]
        timeout: Option<u64>,
    },
    /// Show lifecycle status for one change or all active changes
    Status {
        /// Optional change ID
        id: Option<String>,
        /// Stop after this many seconds, report the phase and how to resume, and exit 124
        /// (default: `SPECSYNC_TIMEOUT`, else no limit)
        #[arg(long, value_name = "SECS")]
        timeout: Option<u64>,
    },
    /// Report ship readiness: tip class, trust guidance, stages, and merge risk
    ShipStatus {
        /// Optional change ID; when omitted, report every active change
        id: Option<String>,
        /// Stop after this many seconds, report the phase and how to resume, and exit 124
        /// (default: `SPECSYNC_TIMEOUT`, else no limit)
        #[arg(long, value_name = "SECS")]
        timeout: Option<u64>,
    },
    /// Archive the change if needed, push the branch, and open or reuse the pull request
    Pr {
        /// Optional change ID; required unless exactly one active change exists
        id: Option<String>,
    },
    /// Preflight ship readiness and finalize when the change is ready
    Ship {
        /// Optional change ID; required unless exactly one active change exists
        id: Option<String>,
        /// Only report; never finalize even when ready
        #[arg(long)]
        dry_run: bool,
        /// After finalize, commit the archive tip if needed and `git push`
        #[arg(long)]
        push: bool,
        /// After push (or when already pushed), poll GitHub check-runs until green/failed/timeout
        #[arg(long)]
        wait: bool,
        /// Max seconds to wait for check-runs when `--wait` is set (default 900)
        #[arg(long, default_value_t = 900)]
        wait_timeout_secs: u64,
    },
    /// Record the mandatory definition approval
    Approve {
        /// Change ID
        id: String,
        /// Person who approved; recorded as a claim, not authenticated identity
        #[arg(long)]
        actor: Option<String>,
        /// Optional approval note
        #[arg(long)]
        note: Option<String>,
        /// Atomically append a marked current/SpecSync-5.0.1 portable definition pair
        #[arg(long)]
        portable_5_0_1: bool,
        /// Relayed decision: the approver's exact words (with --where and --recorded-by)
        #[arg(long)]
        words: Option<String>,
        /// Relayed decision: where and when they said it, including any relay chain
        #[arg(long = "where", value_name = "WHERE")]
        relay_where: Option<String>,
        /// Relayed decision: the agent recording it
        #[arg(long)]
        recorded_by: Option<String>,
        /// Say whether the approval would be accepted and why not, and write nothing
        #[arg(long)]
        dry_run: bool,
    },
    /// Compatibility alias for projects created before approval entered implementation automatically
    #[command(hide = true)]
    Start {
        /// Change ID
        id: String,
    },
    /// Compatibility alias for the verification performed by `change check`
    #[command(hide = true)]
    Verify {
        /// Change ID
        id: String,
    },
    /// Record a scoped human review of the current implementation
    Review {
        /// Change ID
        id: String,
        /// Stable ASCII reviewer name; recorded as a claim, not authenticated identity
        #[arg(long)]
        reviewer: String,
        /// Scoped review verdict
        #[arg(long, value_parser = ["pass", "block"], default_value = "pass")]
        verdict: String,
        /// Relayed decision: the reviewer's exact words (with --where and --recorded-by)
        #[arg(long)]
        words: Option<String>,
        /// Relayed decision: where and when they said it, including any relay chain
        #[arg(long = "where", value_name = "WHERE")]
        relay_where: Option<String>,
        /// Relayed decision: the agent recording it
        #[arg(long)]
        recorded_by: Option<String>,
    },
    /// Reopen stale accepted evidence for a fresh verification and closing approval
    Reopen {
        /// Change ID
        id: String,
        /// Human actor authorizing the audited reopen transition
        #[arg(long)]
        actor: String,
        /// Non-empty reason the accepted delivery evidence became stale
        #[arg(long)]
        reason: String,
    },
    /// Retire obsolete audited-reopened intent without accepting its old implementation
    Retire {
        /// Obsolete audited-reopened change ID
        id: String,
        /// Acting identity, a recorded claim rather than authenticated human identity
        #[arg(long)]
        actor: String,
        /// Why the old intent is obsolete
        #[arg(long)]
        reason: String,
        /// Independently accepted current replacement
        #[arg(long)]
        replacement: String,
        /// Source of the genuine retirement decision, recorded as a claim
        #[arg(long)]
        authority_source: String,
        /// Retained source proof, never authentication of a historical Accepted transition
        #[arg(long, default_value = "accepted-receipt",
            value_parser = ["accepted-receipt", "committed-audited-reopening-unproven"])]
        source_kind: String,
    },
    /// Send an approved, implementing or verifying change back to draft for re-scoping
    SendBack {
        /// Change ID
        id: String,
        /// Human actor authorizing the audited send-back
        #[arg(long)]
        actor: String,
        /// Non-empty reason the approved scope is wrong
        #[arg(long)]
        reason: String,
    },
    /// Repair damaged relayed decisions: put each original back from the last commit or its twin
    /// copy, otherwise remove only the damaged relayed_by (never an approval or review)
    RepairRelays {
        /// Change ID
        id: String,
    },
    /// Correct supported accepted interview metadata through append-only audit evidence
    Correct {
        /// Accepted change ID
        id: String,
        /// Supported interview field to correct
        #[arg(value_parser = ["public_contract", "architecture_risk"])]
        field: String,
        /// Corrected canonical value
        #[arg(value_parser = ["yes", "no"])]
        value: String,
        /// Human actor authorizing the correction
        #[arg(long)]
        actor: String,
        /// Non-empty reason the accepted metadata is inaccurate
        #[arg(long)]
        reason: String,
    },
    /// Correct one or more exact canonical owners used by accepted delivery evidence
    CorrectOwner {
        /// Reopened already-applied change ID
        id: String,
        /// Exact portable input path already covered by the original change (repeatable)
        #[arg(long = "path")]
        paths: Vec<String>,
        /// Canonical module that currently owns the exact path (repeatable; one applies to all paths)
        #[arg(long = "spec")]
        modules: Vec<String>,
        /// Manifest of path/module pairs: JSON `[{path,module}]` or TSV `path<TAB>module` lines
        #[arg(long)]
        manifest: Option<PathBuf>,
        /// Discover every production-source affected path lacking canonical ownership for `--spec`
        #[arg(long = "all-missing", default_value_t = false)]
        all_missing: bool,
        /// Human actor authorizing the ownership correction
        #[arg(long)]
        actor: String,
        /// Non-empty reason the historical acceptance owner was incomplete
        #[arg(long)]
        reason: String,
    },
    /// Legacy compatibility command for an explicit closing approval
    #[command(hide = true)]
    Accept {
        /// Change ID
        id: String,
        /// Human actor recorded in portable approval evidence
        #[arg(long)]
        actor: Option<String>,
        /// Optional acceptance note
        #[arg(long)]
        note: Option<String>,
    },
    /// Move an accepted change into the immutable dated archive
    #[command(hide = true)]
    Archive {
        /// Change ID
        id: String,
    },
    /// Finalize and archive the reviewed change on its existing pull request.
    /// Writes an archive tip for the same PR — merge only after finalize; merging first
    /// orphans verification evidence and blocks every earlier accepted change sharing a
    /// delivery input from archiving until this one is finalized.
    Finalize {
        /// Change ID
        id: String,
    },
    /// Materialize approved deltas and run targeted verification for one change
    Check {
        /// Optional change ID; inferred when exactly one change is being implemented
        id: Option<String>,
        /// Commit the materialized spec and the resulting evidence, verifying again
        /// in between so the recorded evidence matches the committed tree
        #[arg(long)]
        commit: bool,
        /// Push after committing; requires --commit
        #[arg(long)]
        push: bool,
        /// Definition-approval digest that accepts dropping a SHALL sentence,
        /// an acceptance-criterion bullet, or a whole requirement
        #[arg(long)]
        allow_loss: Option<String>,
    },
    /// Audit active change workspaces and living SDD policy/spec coherence
    Audit {
        /// Also re-validate every archived change's own workflow-version history (slow on
        /// long histories; finalize no longer repeats it)
        #[arg(long)]
        archives: bool,
    },
    /// Adopt the current verified lifecycle in an existing project
    Adopt {
        /// Preview adoption without writing files
        #[arg(long)]
        dry_run: bool,
        /// Import source: openspec or speckit (auto-detected when omitted)
        #[arg(long)]
        source: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum LifecycleAction {
    /// Advance a spec to the next lifecycle status
    Promote {
        /// Spec to promote (module name, filename, or path)
        spec: String,
        /// Skip transition validation
        #[arg(long)]
        force: bool,
    },
    /// Move a spec back to the previous lifecycle status
    Demote {
        /// Spec to demote (module name, filename, or path)
        spec: String,
        /// Skip transition validation
        #[arg(long)]
        force: bool,
    },
    /// Set a spec to a specific lifecycle status
    Set {
        /// Spec to update (module name, filename, or path)
        spec: String,
        /// Target status (draft, review, active, stable, deprecated, archived)
        status: String,
        /// Skip transition validation
        #[arg(long)]
        force: bool,
    },
    /// Show lifecycle status of specs (all or filtered)
    Status {
        /// Specific spec to show (shows all if omitted)
        spec: Option<String>,
    },
    /// Show transition history for a spec
    History {
        /// Spec to show history for (module name, filename, or path)
        spec: String,
    },
    /// Dry-run guard evaluation — check if a transition would pass guards
    Guard {
        /// Spec to check (module name, filename, or path)
        spec: String,
        /// Target status to check (checks all valid transitions if omitted)
        target: Option<String>,
    },
    /// Auto-promote all specs that pass their guards
    AutoPromote {
        /// Show what would be promoted without writing files
        #[arg(long)]
        dry_run: bool,
    },
    /// CI enforcement — validate lifecycle rules, exit non-zero on violations
    Enforce {
        /// Require all specs to have a status field
        #[arg(long)]
        require_status: bool,
        /// Flag specs that exceed their max-age for the current status (configured in lifecycle.maxAge)
        #[arg(long)]
        max_age: bool,
        /// Require all specs to be in one of the allowed statuses (configured in lifecycle.allowedStatuses)
        #[arg(long)]
        allowed: bool,
        /// Run all enforcement checks (equivalent to --require-status --max-age --allowed)
        #[arg(long)]
        all: bool,
    },
}

#[derive(Subcommand)]
pub enum McpAction {
    /// Build MCP tools lock from the live tool catalog (print JSON; use --write to persist)
    Lock {
        /// Write `.specsync/mcp-tools.lock.json` (never silent; required for persistence)
        #[arg(long)]
        write: bool,
        /// Include write-mode tools in the catalog (same surface as `mcp --allow-write`)
        #[arg(long)]
        allow_write: bool,
    },
    /// Compare live MCP tool catalog against the committed lock (fail-closed)
    Diff {
        /// Compare against the write-mode catalog
        #[arg(long)]
        allow_write: bool,
    },
}

#[derive(Subcommand)]
pub enum HooksAction {
    /// Install agent instructions and/or git hooks
    Install {
        /// Install CLAUDE.md instructions
        #[arg(long)]
        claude: bool,
        /// Install .cursorrules instructions
        #[arg(long)]
        cursor: bool,
        /// Install .github/copilot-instructions.md
        #[arg(long)]
        copilot: bool,
        /// Install AGENTS.md instructions
        #[arg(long)]
        agents: bool,
        /// Install git pre-commit hook
        #[arg(long)]
        precommit: bool,
        /// Install Claude Code settings.json hook
        #[arg(long)]
        claude_code_hook: bool,
    },
    /// Remove previously installed hooks
    Uninstall {
        /// Remove CLAUDE.md instructions
        #[arg(long)]
        claude: bool,
        /// Remove .cursorrules instructions
        #[arg(long)]
        cursor: bool,
        /// Remove .github/copilot-instructions.md
        #[arg(long)]
        copilot: bool,
        /// Remove AGENTS.md instructions
        #[arg(long)]
        agents: bool,
        /// Remove git pre-commit hook
        #[arg(long)]
        precommit: bool,
        /// Remove Claude Code settings.json hook
        #[arg(long)]
        claude_code_hook: bool,
    },
    /// Show installation status of all hooks
    Status,
}

#[derive(Subcommand)]
pub enum AgentsAction {
    /// Install native skill/command files for AI coding tools
    Install {
        /// Install Claude Code skill + /specsync:create-spec command
        #[arg(long)]
        claude: bool,
        /// Install Cursor skill + /specsync-create-spec command
        #[arg(long)]
        cursor: bool,
        /// Install Codex CLI skill (project-scoped, .codex/skills/)
        #[arg(long)]
        codex: bool,
        /// Install Gemini CLI /specsync:create-spec command
        #[arg(long)]
        gemini: bool,
    },
    /// Remove previously installed skill/command files
    Uninstall {
        /// Remove Claude Code skill + command
        #[arg(long)]
        claude: bool,
        /// Remove Cursor skill + command
        #[arg(long)]
        cursor: bool,
        /// Remove Codex CLI skill
        #[arg(long)]
        codex: bool,
        /// Remove Gemini CLI command
        #[arg(long)]
        gemini: bool,
    },
    /// Show installation status of all agent tools
    Status,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    // REQ-cli-args-025: the doctor grammar.
    #[test]
    fn doctor_parses_its_scan_fix_dry_run_and_named_late_closes() {
        for args in [
            vec!["specsync", "doctor"],
            vec!["specsync", "doctor", "--fix"],
            vec!["specsync", "doctor", "--fix", "--dry-run"],
            vec![
                "specsync",
                "doctor",
                "--fix",
                "--close-late",
                "a",
                "--close-late",
                "b",
                "--actor",
                "X",
                "--reason",
                "Y",
            ],
            vec![
                "specsync",
                "doctor",
                "--fix",
                "--dry-run",
                "--close-late",
                "all",
                "--actor",
                "X",
                "--reason",
                "Y",
            ],
            vec!["specsync", "--json", "doctor"],
        ] {
            assert!(Cli::try_parse_from(&args).is_ok(), "{args:?} must parse");
        }
    }

    // REQ-cli-args-025: a late close needs --fix, an actor and a reason; a dry run needs --fix.
    #[test]
    fn doctor_refuses_a_late_close_or_dry_run_without_its_required_flags() {
        for args in [
            vec![
                "specsync",
                "doctor",
                "--close-late",
                "a",
                "--actor",
                "X",
                "--reason",
                "Y",
            ],
            vec!["specsync", "doctor", "--fix", "--close-late", "a"],
            vec![
                "specsync",
                "doctor",
                "--fix",
                "--close-late",
                "a",
                "--actor",
                "X",
            ],
            vec![
                "specsync",
                "doctor",
                "--fix",
                "--close-late",
                "a",
                "--reason",
                "Y",
            ],
            vec!["specsync", "doctor", "--dry-run"],
        ] {
            assert!(
                Cli::try_parse_from(&args).is_err(),
                "{args:?} must be refused"
            );
        }
        assert!(Cli::try_parse_from(["specsync", "doctor"]).is_ok());
    }

    #[test]
    fn no_subcommand_yields_none_and_text_default() {
        let cli = Cli::try_parse_from(["specsync"]).unwrap();
        assert!(cli.command.is_none());
        assert!(!cli.strict);
        assert_eq!(cli.format, types::OutputFormat::Text);
        assert!(cli.require_coverage.is_none());
    }

    #[test]
    fn global_flags_parse_before_subcommand() {
        let cli = Cli::try_parse_from([
            "specsync",
            "--strict",
            "--require-coverage",
            "80",
            "coverage",
        ])
        .unwrap();
        assert!(cli.strict);
        assert_eq!(cli.require_coverage, Some(80));
        assert!(matches!(cli.command, Some(Command::Coverage)));
    }

    #[test]
    fn json_format_value_enum_parses() {
        let cli = Cli::try_parse_from(["specsync", "--format", "json", "check"]).unwrap();
        assert_eq!(cli.format, types::OutputFormat::Json);
    }

    #[test]
    fn check_collects_flags_and_positional_specs() {
        let cli = Cli::try_parse_from(["specsync", "check", "--fix", "--dry-run", "cli", "parser"])
            .unwrap();
        match cli.command {
            Some(Command::Check {
                fix,
                dry_run,
                specs,
                ..
            }) => {
                assert!(fix);
                assert!(dry_run);
                assert_eq!(specs, vec!["cli".to_string(), "parser".to_string()]);
            }
            _ => panic!("expected a Check command"),
        }
    }

    #[test]
    fn check_accepts_repeatable_spec_flag() {
        let cli = Cli::try_parse_from(["specsync", "check", "--spec", "auth", "--spec", "billing"])
            .unwrap();
        match cli.command {
            Some(Command::Check { spec, specs, .. }) => {
                assert_eq!(spec, vec!["auth".to_string(), "billing".to_string()]);
                assert!(specs.is_empty());
            }
            _ => panic!("expected a Check command"),
        }
    }

    #[test]
    fn stale_threshold_defaults_and_overrides() {
        let default = Cli::try_parse_from(["specsync", "stale"]).unwrap();
        assert!(matches!(
            default.command,
            Some(Command::Stale { threshold: 5 })
        ));

        let overridden = Cli::try_parse_from(["specsync", "stale", "--threshold", "10"]).unwrap();
        assert!(matches!(
            overridden.command,
            Some(Command::Stale { threshold: 10 })
        ));
    }

    #[test]
    fn exclude_status_splits_on_commas() {
        let cli = Cli::try_parse_from([
            "specsync",
            "--exclude-status",
            "deprecated,archived",
            "check",
        ])
        .unwrap();
        assert_eq!(cli.exclude_status, vec!["deprecated", "archived"]);
    }

    #[test]
    fn merge_install_refuses_dry_run_and_all() {
        for flag in ["--dry-run", "--all"] {
            assert!(
                Cli::try_parse_from(["specsync", "merge", "--install", flag]).is_err(),
                "merge --install {flag} parsed"
            );
        }
        assert!(Cli::try_parse_from(["specsync", "merge", "--install"]).is_ok());
    }

    /// REQ-cli-args-026: `history` takes one required module and the global output flags.
    #[test]
    fn history_takes_one_required_module() {
        let cli = Cli::try_parse_from(["specsync", "history", "auth"]).unwrap();
        assert!(matches!(cli.command, Some(Command::History { ref module }) if module == "auth"));
        let json =
            Cli::try_parse_from(["specsync", "--format", "json", "history", "auth"]).unwrap();
        assert_eq!(json.format, types::OutputFormat::Json);
        assert!(Cli::try_parse_from(["specsync", "history"]).is_err());
        assert!(Cli::try_parse_from(["specsync", "history", "auth", "billing"]).is_err());
    }

    #[test]
    fn unknown_subcommand_is_rejected() {
        assert!(Cli::try_parse_from(["specsync", "definitely-not-a-command"]).is_err());
    }

    #[test]
    fn non_numeric_threshold_is_rejected() {
        assert!(Cli::try_parse_from(["specsync", "stale", "--threshold", "abc"]).is_err());
    }

    #[test]
    fn score_minimum_is_bounded_to_zero_through_one_hundred() {
        let cli =
            Cli::try_parse_from(["specsync", "score", "--min-score", "80", "generator"]).unwrap();
        assert!(matches!(
            cli.command,
            Some(Command::Score {
                min_score: Some(80),
                ..
            })
        ));
        assert!(Cli::try_parse_from(["specsync", "score", "--min-score", "101"]).is_err());
    }

    #[test]
    fn change_new_collects_sdd_scope() {
        let cli = Cli::try_parse_from([
            "specsync",
            "change",
            "new",
            "Add passkeys",
            "--kind",
            "feature",
            "--spec",
            "auth",
            "--path",
            "src/auth.rs",
        ])
        .unwrap();
        assert!(matches!(
            cli.command,
            Some(Command::Change {
                action: ChangeAction::New { .. }
            })
        ));
    }

    /// REQ-cli-args-relayed-decision-001: the relayed-decision flags parse on approve and review,
    /// and both commands parse exactly as before without them.
    #[test]
    fn change_approve_and_review_take_an_optional_relayed_decision() {
        let relayed = Cli::try_parse_from([
            "specsync",
            "change",
            "approve",
            "add-passkeys",
            "--actor",
            "Ada",
            "--words",
            "Approve it",
            "--where",
            "orc tab",
            "--recorded-by",
            "agent",
        ])
        .unwrap();
        assert!(matches!(
            relayed.command,
            Some(Command::Change {
                action: ChangeAction::Approve {
                    actor: Some(actor),
                    words: Some(words),
                    relay_where: Some(relay_where),
                    recorded_by: Some(recorded_by),
                    ..
                }
            }) if actor == "Ada" && words == "Approve it" && relay_where == "orc tab"
                && recorded_by == "agent"
        ));
        let review = Cli::try_parse_from([
            "specsync",
            "change",
            "review",
            "add-passkeys",
            "--reviewer",
            "Ada",
            "--words",
            "Pass it",
            "--where",
            "orc tab",
            "--recorded-by",
            "agent",
        ])
        .unwrap();
        assert!(matches!(
            review.command,
            Some(Command::Change {
                action: ChangeAction::Review {
                    words: Some(words),
                    relay_where: Some(_),
                    recorded_by: Some(_),
                    ..
                }
            }) if words == "Pass it"
        ));
        let plain = Cli::try_parse_from(["specsync", "change", "approve", "add-passkeys"]).unwrap();
        assert!(matches!(
            plain.command,
            Some(Command::Change {
                action: ChangeAction::Approve {
                    actor: None,
                    words: None,
                    relay_where: None,
                    recorded_by: None,
                    portable_5_0_1: false,
                    ..
                }
            })
        ));
    }

    /// REQ-cli-args-027 (#1091): `change approve` accepts `--dry-run` with its other flags and
    /// the global output flags.
    #[test]
    fn change_approve_accepts_a_dry_run() {
        for arguments in [
            &["specsync", "change", "approve", "add-passkeys", "--dry-run"][..],
            &[
                "specsync",
                "--json",
                "change",
                "approve",
                "add-passkeys",
                "--dry-run",
                "--actor",
                "Ada",
            ][..],
        ] {
            let parsed = Cli::try_parse_from(arguments);
            assert!(parsed.is_ok(), "{arguments:?} does not parse");
            assert!(matches!(
                parsed.ok().and_then(|cli| cli.command),
                Some(Command::Change {
                    action: ChangeAction::Approve { dry_run: true, .. }
                })
            ));
        }
        // The dry run is off unless it is asked for.
        let plain = Cli::try_parse_from(["specsync", "change", "approve", "add-passkeys"]);
        assert!(matches!(
            plain.ok().and_then(|cli| cli.command),
            Some(Command::Change {
                action: ChangeAction::Approve { dry_run: false, .. }
            })
        ));
    }

    /// REQ-cli-args-028: `change check` accepts `--allow-loss` and help names it.
    #[test]
    fn change_check_accepts_allow_loss() {
        let allowing = Cli::try_parse_from([
            "specsync",
            "change",
            "check",
            "CHG-0001-passkeys",
            "--allow-loss",
            "abcdef123456",
        ])
        .unwrap();
        assert!(matches!(
            allowing.command,
            Some(Command::Change {
                action: ChangeAction::Check {
                    allow_loss: Some(digest),
                    ..
                }
            }) if digest == "abcdef123456"
        ));
        let mut command = Cli::command();
        let help = command
            .find_subcommand_mut("change")
            .and_then(|change| change.find_subcommand_mut("check"))
            .map(|check| check.render_help().to_string())
            .unwrap_or_default();
        assert!(help.contains("--allow-loss"), "{help}");
    }

    #[test]
    fn change_check_review_and_finalize_are_plain_commands() {
        let check =
            Cli::try_parse_from(["specsync", "change", "check", "CHG-0001-passkeys"]).unwrap();
        assert!(matches!(
            check.command,
            Some(Command::Change {
                action: ChangeAction::Check {
                    id: Some(id),
                    commit: false,
                    push: false,
                    allow_loss: None,
                }
            }) if id == "CHG-0001-passkeys"
        ));

        // --commit and --push are opt-in; plain `change check` must stay unchanged.
        let committing = Cli::try_parse_from([
            "specsync",
            "change",
            "check",
            "CHG-0001-passkeys",
            "--commit",
            "--push",
        ])
        .unwrap();
        assert!(matches!(
            committing.command,
            Some(Command::Change {
                action: ChangeAction::Check {
                    commit: true,
                    push: true,
                    allow_loss: None,
                    ..
                }
            })
        ));

        let review = Cli::try_parse_from([
            "specsync",
            "change",
            "review",
            "CHG-0001-passkeys",
            "--reviewer",
            "Independent agent",
        ])
        .unwrap();
        assert!(matches!(
            review.command,
            Some(Command::Change {
                action: ChangeAction::Review {
                    id,
                    reviewer,
                    verdict,
                    ..
                }
            }) if id == "CHG-0001-passkeys"
                && reviewer == "Independent agent"
                && verdict == "pass"
        ));

        let blocked = Cli::try_parse_from([
            "specsync",
            "change",
            "review",
            "CHG-0001-passkeys",
            "--reviewer",
            "Independent agent",
            "--verdict",
            "block",
        ])
        .unwrap();
        assert!(matches!(
            blocked.command,
            Some(Command::Change {
                action: ChangeAction::Review { verdict, .. }
            }) if verdict == "block"
        ));

        let finalize =
            Cli::try_parse_from(["specsync", "change", "finalize", "CHG-0001-passkeys"]).unwrap();
        assert!(matches!(
            finalize.command,
            Some(Command::Change {
                action: ChangeAction::Finalize { id }
            }) if id == "CHG-0001-passkeys"
        ));

        let ship_status =
            Cli::try_parse_from(["specsync", "change", "ship-status", "CHG-0001-passkeys"])
                .unwrap();
        assert!(matches!(
            ship_status.command,
            Some(Command::Change {
                action: ChangeAction::ShipStatus { id: Some(id), .. }
            }) if id == "CHG-0001-passkeys"
        ));

        let ship = Cli::try_parse_from([
            "specsync",
            "change",
            "ship",
            "CHG-0001-passkeys",
            "--dry-run",
        ])
        .unwrap();
        assert!(matches!(
            ship.command,
            Some(Command::Change {
                action: ChangeAction::Ship {
                    id: Some(id),
                    dry_run: true,
                    push: false,
                    wait: false,
                    wait_timeout_secs: 900,
                }
            }) if id == "CHG-0001-passkeys"
        ));

        let ship_push = Cli::try_parse_from([
            "specsync",
            "change",
            "ship",
            "CHG-0001-passkeys",
            "--push",
            "--wait",
            "--wait-timeout-secs",
            "120",
        ])
        .unwrap();
        assert!(matches!(
            ship_push.command,
            Some(Command::Change {
                action: ChangeAction::Ship {
                    id: Some(id),
                    dry_run: false,
                    push: true,
                    wait: true,
                    wait_timeout_secs: 120,
                }
            }) if id == "CHG-0001-passkeys"
        ));
    }

    #[test]
    fn change_reopen_requires_and_collects_audit_inputs() {
        let cli = Cli::try_parse_from([
            "specsync",
            "change",
            "reopen",
            "CHG-0001-passkeys",
            "--actor",
            "Ada Reviewer",
            "--reason",
            "Final review changed governed inputs",
        ])
        .unwrap();
        assert!(matches!(
            cli.command,
            Some(Command::Change {
                action: ChangeAction::Reopen {
                    id,
                    actor,
                    reason,
                }
            }) if id == "CHG-0001-passkeys"
                && actor == "Ada Reviewer"
                && reason == "Final review changed governed inputs"
        ));
        assert!(
            Cli::try_parse_from([
                "specsync",
                "change",
                "reopen",
                "CHG-0001-passkeys",
                "--actor",
                "Ada Reviewer",
            ])
            .is_err()
        );
        assert!(
            Cli::try_parse_from([
                "specsync",
                "change",
                "reopen",
                "CHG-0001-passkeys",
                "--reason",
                "Review fix",
            ])
            .is_err()
        );
    }

    #[test]
    fn change_send_back_requires_and_collects_audit_inputs() {
        let cli = Cli::try_parse_from([
            "specsync",
            "change",
            "send-back",
            "add-passkeys",
            "--actor",
            "Ada Reviewer",
            "--reason",
            "The session code moved",
        ])
        .unwrap();
        assert!(matches!(
            cli.command,
            Some(Command::Change {
                action: ChangeAction::SendBack {
                    id,
                    actor,
                    reason,
                }
            }) if id == "add-passkeys"
                && actor == "Ada Reviewer"
                && reason == "The session code moved"
        ));
        for missing in [
            ["--actor", "Ada Reviewer"],
            ["--reason", "The session code moved"],
        ] {
            let mut args = vec!["specsync", "change", "send-back", "add-passkeys"];
            args.extend(missing);
            assert!(Cli::try_parse_from(args).is_err());
        }
    }

    /// REQ-cli-args-relay-repair-001: `change repair-relays <id>` takes the change id and nothing
    /// else, is listed in `change` help, and leaves the rest of the change grammar as it was.
    #[test]
    fn change_repair_relays_takes_only_the_change_id() {
        let cli =
            Cli::try_parse_from(["specsync", "change", "repair-relays", "add-passkeys"]).unwrap();
        assert!(matches!(
            cli.command,
            Some(Command::Change {
                action: ChangeAction::RepairRelays { id }
            }) if id == "add-passkeys"
        ));
        assert!(Cli::try_parse_from(["specsync", "change", "repair-relays"]).is_err());
        assert!(
            Cli::try_parse_from([
                "specsync",
                "change",
                "repair-relays",
                "add-passkeys",
                "--actor",
                "Ada Reviewer",
            ])
            .is_err()
        );
        assert!(Cli::try_parse_from(["specsync", "change", "repair-relays", "a", "b"]).is_err());
        let help = match Cli::try_parse_from(["specsync", "change", "--help"]) {
            Err(error) => error.to_string(),
            Ok(_) => panic!("`change --help` prints help"),
        };
        assert!(help.contains("repair-relays"), "{help}");
        assert!(matches!(
            Cli::try_parse_from(["specsync", "change", "status", "add-passkeys"])
                .unwrap()
                .command,
            Some(Command::Change {
                action: ChangeAction::Status { .. }
            })
        ));
    }

    #[test]
    fn change_audit_archives_is_opt_in_and_independent_of_strict() {
        let parse = |args: &[&str]| match Cli::try_parse_from(args).unwrap().command {
            Some(Command::Change {
                action: ChangeAction::Audit { archives },
            }) => archives,
            _ => panic!("not a change audit"),
        };
        assert!(!parse(&["specsync", "change", "audit"]));
        assert!(!parse(&["specsync", "--strict", "change", "audit"]));
        assert!(parse(&["specsync", "change", "audit", "--archives"]));
        assert!(parse(&[
            "specsync",
            "--strict",
            "change",
            "audit",
            "--archives"
        ]));
    }

    #[test]
    fn change_correct_requires_supported_values_and_audit_inputs() {
        let cli = Cli::try_parse_from([
            "specsync",
            "change",
            "correct",
            "CHG-0001-passkeys",
            "public_contract",
            "yes",
            "--actor",
            "Ada Reviewer",
            "--reason",
            "The accepted delta changed public behavior",
        ])
        .unwrap();
        assert!(matches!(
            cli.command,
            Some(Command::Change {
                action: ChangeAction::Correct {
                    id,
                    field,
                    value,
                    actor,
                    reason,
                }
            }) if id == "CHG-0001-passkeys"
                && field == "public_contract"
                && value == "yes"
                && actor == "Ada Reviewer"
                && reason == "The accepted delta changed public behavior"
        ));
        assert!(
            Cli::try_parse_from([
                "specsync",
                "change",
                "correct",
                "CHG-0001-passkeys",
                "acceptance_criteria",
                "yes",
                "--actor",
                "Ada",
                "--reason",
                "Wrong field",
            ])
            .is_err()
        );
        assert!(
            Cli::try_parse_from([
                "specsync",
                "change",
                "correct",
                "CHG-0001-passkeys",
                "architecture_risk",
                "maybe",
                "--actor",
                "Ada",
                "--reason",
                "Wrong value",
            ])
            .is_err()
        );
        assert!(
            Cli::try_parse_from([
                "specsync",
                "change",
                "correct",
                "CHG-0001-passkeys",
                "architecture_risk",
                "yes",
                "--actor",
                "Ada",
            ])
            .is_err()
        );
    }

    #[test]
    fn change_correct_owner_requires_exact_scope_and_audit_inputs() {
        let cli = Cli::try_parse_from([
            "specsync",
            "change",
            "correct-owner",
            "CHG-0001-passkeys",
            "--path",
            "src/auth.rs",
            "--spec",
            "auth",
            "--actor",
            "Ada Reviewer",
            "--reason",
            "The historical manifest omitted the canonical owner",
        ])
        .unwrap();
        assert!(matches!(
            cli.command,
            Some(Command::Change {
                action: ChangeAction::CorrectOwner {
                    id,
                    paths,
                    modules,
                    manifest: None,
                    all_missing: false,
                    actor,
                    reason,
                }
            }) if id == "CHG-0001-passkeys"
                && paths == ["src/auth.rs"]
                && modules == ["auth"]
                && actor == "Ada Reviewer"
                && reason == "The historical manifest omitted the canonical owner"
        ));
        let batch = Cli::try_parse_from([
            "specsync",
            "change",
            "correct-owner",
            "CHG-0001-passkeys",
            "--path",
            "src/a.rs",
            "--path",
            "src/b.rs",
            "--spec",
            "auth",
            "--actor",
            "Ada Reviewer",
            "--reason",
            "Batch omitted owners",
        ])
        .unwrap();
        assert!(matches!(
            batch.command,
            Some(Command::Change {
                action: ChangeAction::CorrectOwner {
                    paths,
                    modules,
                    all_missing: false,
                    ..
                }
            }) if paths == ["src/a.rs", "src/b.rs"] && modules == ["auth"]
        ));
        assert!(
            Cli::try_parse_from([
                "specsync",
                "change",
                "correct-owner",
                "CHG-0001-passkeys",
                "--path",
                "src/auth.rs",
                "--spec",
                "auth",
                "--actor",
                "Ada Reviewer",
            ])
            .is_err()
        );
        assert!(
            Cli::try_parse_from([
                "specsync",
                "change",
                "correct-owner",
                "CHG-0001-passkeys",
                "--all-missing",
                "--spec",
                "auth",
                "--actor",
                "Ada Reviewer",
                "--reason",
                "Discover missing owners",
            ])
            .is_ok()
        );
    }

    #[test]
    fn init_repair_preserves_global_format_grammar_without_force_mode() {
        let repaired = Cli::try_parse_from(["specsync", "init", "--repair", "--json"]).unwrap();
        assert!(repaired.json);
        assert!(matches!(
            repaired.command,
            Some(Command::Init { repair: true })
        ));

        let plain = Cli::try_parse_from(["specsync", "--format", "csv", "init"]).unwrap();
        assert_eq!(plain.format, crate::types::OutputFormat::Csv);
        assert!(matches!(
            plain.command,
            Some(Command::Init { repair: false })
        ));

        assert!(Cli::try_parse_from(["specsync", "init", "--force"]).is_err());
    }

    #[test]
    fn change_historical_reconciliation_requires_explicit_actor_and_reason() {
        let cli = Cli::try_parse_from([
            "specsync",
            "change",
            "reconcile-history",
            "repair-history",
            "--actor",
            "Scope owner",
            "--reason",
            "Acknowledge unproven history",
        ])
        .unwrap();
        assert!(
            matches!(cli.command, Some(Command::Change { action: ChangeAction::ReconcileHistory { id, actor, reason } }) if id == "repair-history" && actor == "Scope owner" && reason == "Acknowledge unproven history")
        );
        assert!(
            Cli::try_parse_from([
                "specsync",
                "change",
                "reconcile-history",
                "repair-history",
                "--actor",
                "Scope owner"
            ])
            .is_err()
        );
        assert!(
            Cli::try_parse_from([
                "specsync",
                "change",
                "reconcile-history",
                "repair-history",
                "--reason",
                "Unproven history"
            ])
            .is_err()
        );
    }
}

#[cfg(test)]
mod recovery_retire_grammar {
    use super::*;
    use clap::Parser;

    #[test]
    fn recovery_retire_grammar_requires_explicit_authority_and_replacement() {
        let complete = [
            "specsync",
            "change",
            "retire",
            "old",
            "--actor",
            "Synthetic agent",
            "--reason",
            "Obsolete",
            "--replacement",
            "current",
            "--authority-source",
            "Synthetic authority",
        ];
        assert!(
            Cli::try_parse_from(complete).is_ok(),
            "retire must expose its nonacceptance inputs"
        );
        for flag in ["--actor", "--reason", "--replacement", "--authority-source"] {
            let index = complete.iter().position(|item| *item == flag).unwrap();
            let mut missing = complete.to_vec();
            missing.drain(index..index + 2);
            assert!(
                Cli::try_parse_from(missing).is_err(),
                "missing {flag} must refuse before mutation"
            );
        }
    }
}
