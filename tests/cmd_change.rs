// Integration tests for the `change` command's review staleness ignore-set.
//
// REQ-cmd-change-050 (#1193): the review staleness check ignores the same path
// set verification staleness ignores — `.chough/archive/`, `.chough/bugs/` and
// `.chough/sessions/`, read from the one validated `verification_ignored_paths`
// list — so committing Chough's own records after a review no longer stales it,
// while any file outside the set still does.
//
// This file is its own test target — Cargo discovers `tests/cmd_change.rs`
// without a manifest change — because
// `.chough/cases/cmd_change.fix-1193-review-staleness.cases.toml` binds
// `cargo test --locked --test cmd_change -- --exact <test>`. It mirrors
// `tests/integration.rs`: a self-contained harness that drives the real binary
// through the documented lifecycle, with the fixture modeled on the
// `VerificationIgnoredCli` fixture in `tests/integration/change.rs`.

use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

/// The ignore set this repository's `.specsync/sdd.json` gives verification —
/// and, since REQ-cmd-change-050, review: Chough's own record folders.
const CHOUGH_RECORDS: [&str; 3] = [".chough/archive/", ".chough/bugs/", ".chough/sessions/"];

/// The binary under the same environment hygiene `tests/integration/helpers.rs`
/// gives it: no inherited GitHub or SpecSync state, and the tool's own cache and
/// state folders pointed into the system temporary directory so no test writes
/// into the cache folder of whoever runs the suite.
fn specsync_env_only() -> Command {
    let mut cmd = Command::cargo_bin("specsync").unwrap();
// Integration tests for fix-1190: REQ-change-178 + REQ-cmd-change-048
// (affected_paths are paths — refused at `change new`, named at ready, warned
// at approve/check) and REQ-cmd-change-049 (ship-status runs audit's
// meaningful-paths coverage comparison). This file is its own integration test
// target — Cargo discovers `tests/cmd_change.rs` as the `cmd_change` target
// with no manifest change — mirroring how `tests/integration.rs` declares its
// modules. Every test drives the real `specsync` binary against a temporary
// git project; nothing here is a unit of the library.

use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::TempDir;

/// The plan artifact's substantive content, as the integration suite's
/// helpers define it: an approval refuses a scaffold-only plan.
const SUBSTANTIVE_PLAN: &str = "# Plan\n\n## Approach\n\nDo the work.\n\n## Out of scope\n\nLeave unrelated work alone.\n\n## Steps\n\nLand the change.\n\n## Risks\n\nnone\n\n## Constraints consulted\n\nnone\n";

/// The `lib` module spec every fixture carries, owning `src/lib.rs`.
const LIB_SPEC: &str = "---\nmodule: lib\nversion: 1\nstatus: stable\nfiles:\n  - src/lib.rs\n---\n\n# Lib\n\n## Purpose\n\nLibrary entry point.\n\n## Public API\n\nNone.\n\n## Invariants\n\nStable.\n\n## Behavioral Examples\n\nWorks.\n\n## Error Cases\n\nNone.\n\n## Dependencies\n\nNone.\n\n## Change Log\n\n| Date | Change |\n|------|--------|\n| 2026-01-01 | Initial |\n";

/// The specsync binary with the harness env hygiene the integration suite
/// uses: no CI environment inherited, no `SPECSYNC_*` overrides, and
/// SpecSync's own cache and state folders pointed at the system temporary
/// directory so no test writes into whoever runs the suite's real folders.
fn specsync() -> Command {
    let mut cmd = Command::new(assert_cmd::cargo::cargo_bin("specsync"));
    cmd.env_remove("GITHUB_EVENT_NAME");
    cmd.env_remove("GITHUB_BASE_REF");
    for (key, _) in std::env::vars() {
        if key.starts_with("SPECSYNC_") {
            cmd.env_remove(key);
        }
    }
    cmd.env(
        "XDG_CACHE_HOME",
        std::env::temp_dir().join("specsync-integration-cache-home"),
    );
    cmd.env(
        "XDG_STATE_HOME",
        std::env::temp_dir().join("specsync-integration-state-home"),
    );
    cmd
}

<<<<<<< HEAD
struct ReviewStalenessFixture {
    _temp: TempDir,
    root: PathBuf,
    id: String,
}

impl ReviewStalenessstruct ReviewStalenessFixture {
    _temp: TempDir,
    root: PathBuf,
    id: String,
}

impl ReviewStalenessFixture {
    fn git(&self, args: &[&str]) {
        let output = Command::new("git")
            .args(args)
            .current_dir(&self.root)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn run(&self, args: &[&str]) -> assert_cmd::assert::Assert {
        let mut cmd = specsync_env_only();
        cmd.args(["--root", self.root.to_str().unwrap()]).args(args);
        cmd.assert()
    }

    fn write(&self, relative: &str, content: &str) {
        let path = self.root.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn commit(&self, paths: &[&str], message: &str) {
        for path in paths {
            self.git(&["add", path]);
        }
        self.git(&["commit", "-m", message]);
    }

    /// A Git project at the repository root with the Chough record folders in
    /// `verification_ignored_paths`, one approved bug-fix change for `auth`
    /// implemented and verified, and a scoped review recorded on a clean tree.
    fn reviewed() -> Self {
        let temp = TempDir::new().unwrap();
        let root = temp.path().to_path_buf();
        let fixture = Self {
            _temp: temp,
            root,
            id: "ship-the-auth-module".into(),
        };
        fixture.git(&["init", "-b", "main"]);
        fixture.git(&["config", "user.email", "test@example.com"]);
        fixture.git(&["config", "user.name", "Test"]);
        fixture.write("src/auth.rs", "// Authentication module.\n");
        fixture.write(
            "specs/auth/auth.spec.md",
            "---\nmodule: auth\nversion: 1\nstatus: stable\nfiles:\n  - src/auth.rs\n---\n\n# Auth\n\n## Purpose\n\nAuthentication.\n\n## Public API\n\nNone.\n\n## Invariants\n\nStable.\n\n## Behavioral Examples\n\nWorks.\n\n## Error Cases\n\nNone.\n\n## Dependencies\n\nNone.\n\n## Change Log\n\n| Date | Change |\n|------|--------|\n| 2026-01-01 | Initial |\n",
        );
        fixture.write(
            ".specsync/sdd.json",
            &serde_json::to_string_pretty(&json!({
                "version": 2,
                "enabled": true,
                "require_change_for_meaningful_files": false,
                "meaningful_paths": ["src/", ".specsync/sdd.json"],
                "ignored_paths": [".specsync/"],
                "verification_ignored_paths": CHOUGH_RECORDS,
                "verification_commands": ["true"],
                "custom_artifacts": {},
                "principles_file": null
            }))
            .unwrap(),
        );
        fixture.git(&["add", "--all"]);
        fixture.git(&["commit", "-m", "base"]);
        let id = fixture.id.clone();
        fixture
            .run(&[
                "change",
                "new",
                "Ship the auth module",
                "--kind",
                "bug-fix",
                "--spec",
                "auth",
                "--path",
                "src/auth.rs",
                "--no-spec-change",
                "--rationale",
                "Internal behavior only",
            ])
            .success();
        for (question, answer) in [
            ("acceptance_criteria", "The auth module ships"),
            ("public_contract", "no"),
            ("architecture_risk", "no"),
        ] {
            fixture
                .run(&["change", "answer", &id, question, answer])
                .success();
        }
        let workspace = fixture.root.join(".specsync/changes").join(&id);
        let state: Value =
            serde_json::from_str(&fs::read_to_string(workspace.join("state.json")).unwrap())
                .unwrap();
        assert_eq!(state["workflow_version"], 2);
        for artifact in state["selected_artifacts"].as_array().unwrap() {
            let name = artifact.as_str().unwrap();
            let content = match name {
                "tasks" => "# Tasks\n\n- [x] Ship the module.\n",
                "plan" => {
                    "# Plan\n\n## Approach\n\nDo the work.\n\n## Out of scope\n\nLeave unrelated work alone.\n\n## Steps\n\nLand the change.\n\n## Risks\n\nnone\n\n## Constraints consulted\n\nnone\n"
                }
                _ => "# Complete\n\nReviewed auth delivery.\n",
            };
            fs::write(workspace.join(format!("{name}.md")), content).unwrap();
        }
        fixture
            .run(&["change", "approve", &id, "--actor", "Reviewer"])
            .success();
        fixture.write("src/auth.rs", "// Authentication module, shipped.\n");
        fixture.git(&["add", "--all"]);
        fixture.git(&["commit", "-m", "implement"]);
        fixture.run(&["change", "check", &id, "--commit"]).success();
        fixture
            .run(&[
                "change",
                "review",
                &id,
                "--reviewer",
                "Independent reviewer",
            ])
            .success();
        fixture
    }

    /// The descendant walk's refusal message names the path the post-review
    /// commit touched; no blocker or stderr may carry it while only ignored
    /// paths moved.
    fn assert_no_walk_blocker(&self) {
        let output = self
            .run(&["--json", "change", "ship-status", &self.id])
            .success()
            .get_output()
            .stdout
            .clone();
        let report: Value = serde_json::from_slice(&output).unwrap();
        let walk = "outside this change's own lifecycle records";
        assert!(
            !report["blockers"]
                .as_array()
                .unwrap()
                .iter()
                .any(|blocker| blocker.as_str().unwrap().contains(walk)),
            "no walk blocker is expected: {report}"
        );
        assert_eq!(
            report["ready_to_finalize"], true,
            "review must be current after an ignored-only commit: {report}"
        );
    }
}

// DISCRIMINATOR for REQ-cmd-change-050 (#1193), red before the fix: on the
// unfixed binary the sessions-only commit stales the review through the
// descendant walk and `change ship` refuses with the stale-review error.
// Verifies REQ-cmd-change-050.
#[test]
fn a_review_survives_a_sessions_only_commit_and_a_product_file_commit_still_stales_it() {
    let fixture = ReviewStalenessFixture::reviewed();
    let id = fixture.id.clone();

    // AC4: `change status` shows the review ignore-set equal to the
    // verification one — both lines printed from the one shared list.
    let listed = CHOUGH_RECORDS.join(", ");
    let status = fixture
        .run(&["change", "status", &id])
        .success()
        .get_output()
        .stdout
        .clone();
    let status = String::from_utf8_lossy(&status);
    assert!(
        status.contains(&format!("Verification ignores: {listed}")),
        "{status}"
    );
    assert!(
        status.contains(&format!("Review ignores: {listed}")),
        "status must show the review ignore-set: {status}"
    );

    // AC3: a commit touching a file outside the ignore-set still marks the review
    // stale and ship refuses, exactly as today. Refresh verification first, so
    // verification is current and the refusal can only be the review's: the
    // descendant walk stales it on the product path, exactly as before the fix.
    fixture.write("src/auth.rs", "// Authentication module, refined.\n");
    fixture.commit(&["src/auth.rs"], "refine after the review");
    fixture.run(&["change", "check", &id, "--commit"]).success();
    fixture
        .run(&["change", "ship", &id])
        .failure()
        .stderr(predicate::str::contains("scoped review is stale"));
    let shipped = fixture
        .run(&["--json", "change", "ship-status", &id])
        .get_output()
        .stdout
        .clone();
    let shipped: Value = serde_json::from_slice(&shipped).unwrap();
    // Verification is current again after the re-check, yet the review is still
    // stale: the product-file commit in the descendant history is what stales
    // it, exactly as before the fix.
    assert_eq!(
        shipped["review_currency"], "stale",
        "the product-file commit must stale the review: {shipped}"
    );
    assert_eq!(shipped["ready_to_finalize"], false, "{shipped}");
    assert!(
        shipped["blockers"]
            .as_array()
            .unwrap()
            .iter()
            .any(|blocker| blocker.as_str().unwrap().contains("scoped review is stale")),
        "{shipped}"
    );

    // Re-record the review on the new tip so the ignored-only commits below are
    // what ship has to survive.
    fixture
        .run(&[
            "change",
            "review",
            &id,
            "--reviewer",
            "Independent reviewer",
        ])
        .success();

    // AC1 and AC2: commits touching only `.chough/sessions/`, `.chough/archive/`
    // and `.chough/bugs/` leave the review current, and ship proceeds.
    fixture.write(".chough/sessions/2026-12-19-x/session.md", "# Session\n");
    fixture.commit(&[".chough/sessions/"], "record a session");
    fixture.assert_no_walk_blocker();
    fixture.write(".chough/archive/2026-12-19-x/session.md", "# Archived\n");
    fixture.commit(&[".chough/archive/"], "record an archive");
    fixture.assert_no_walk_blocker();
    fixture.write(".chough/bugs/1193.md", "# Bug\n");
    fixture.commit(&[".chough/bugs/"], "record a bug");
    fixture.assert_no_walk_blocker();

    fixture.run(&["change", "ship", &id]).success();
}

use std::process::Command as StdCommand;

/// The carried-archive sentence (#1191), word for word as
/// `.github/scripts/archive-readiness.sh` prints it and `pull_request_archive_sentence`
/// in `src/commands/change.rs` returns it.
const CARRIED_ARCHIVE_SENTENCE: &str = "A SpecSync change was carried and archived by this pull request (.specsync/archive/) — nothing to add.";

/// The zero-workspace sentence (#1184), unchanged by #1191.
const ZERO_CHANGE_SENTENCE: &str = "No SpecSync change workspace on this pull request. If it changes product code, consider whether it needs a change; docs and CI-only pull requests are fine.";

fn git(root: &Path, args: &[&str]) {
    let output = StdCommand::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .unwrap_or_else(|error| panic!("git {args:?} failed to run: {error}"));
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {} failed: {}",
        args.join(" "),
origin` (with `origin/HEAD`
/// pointing at it) and whose `HEAD` is a pull-request branch cut from `main` —
/// the shape the Archive gate reads on CI. The callers own the returned
/// A git project whose `main` is pushed to a bare `origin` (with `origin/HEAD`
/// pointing at it) and whose `HEAD` is a pull-request branch cut from `main` —
/// the shape the Archive gate reads on CI. The callers own the returned
/// directories; both live until the test ends.
fn pull_request_project() -> (TempDir, TempDir, PathBuf) {
    let origin_dir = TempDir::new().expect("temp origin");
    let origin = origin_dir.path().join("origin.git");
    git(
        origin_dir.path(),
        &[
            "init",
            "-q",
            "--bare",
            "-b",
            "main",
            origin.to_str().unwrap(),
        ],
    );

    let work_dir = TempDir::new().expect("temp project");
    let root = work_dir.path().join("project");
    fs::create_dir(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@example.com"]);
    git(&root, &["config", "user.name", "T"]);
    fs::write(root.join("README.md"), "# fixture\n").unwrap();
    git(&root, &["add", "README.md"]);
    git(&root, &["commit", "-qm", "seed"]);
    git(
        &root,
        &["remote", "add", "origin", origin.to_str().unwrap()],
    );
    git(&root, &["push", "-q", "origin", "main"]);
    git(&root, &["remote", "set-head", "origin", "main"]);
    git(&root, &["checkout", "-q", "-b", "carried-pr"]);
    (origin_dir, work_dir, root)
}

/// The specsync binary with the harness env hygiene the integration tests use.
fn specsync(root: &Path) -> Command {
    let mut command = Command::cargo_bin("specsync").expect("specsync binary");
    command.env_remove("GITHUB_EVENT_NAME");
    command.env_remove("GITHUB_BASE_REF");
    for (key, _) in std::env::vars() {
        if key.starts_with("SPECSYNC_") {
            command.env_remove(key);
        }
    }
    command.env(
        "XDG_CACHE_HOME",
        std::env::temp_dir().join("specsync-integration-cache-home"),
    );
    command.env(
        "XDG_STATE_HOME",
        std::env::temp_dir().join("specsync-integration-state-home"),
    );
    command.current_dir(root);
    command
}

/// Run the Archive gate the way `change status` does and return its stdout and
/// exit status.
fn gate_output(root: &Path) -> (String, bool) {
    let output = specsync(root)
        .args(["change", "status"])
        .output()
        .expect("run specsync change status");
    (
        String::from_utf8_lossy(&output.stdout).to_string(),
        output.status.success(),
    )
}

fn archive_readiness_script() -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/scripts/archive-readiness.sh"),
    )
    .expect("read .github/scripts/archive-readiness.sh")
}

#[test]
fn a_pull_request_that_carried_and_archived_a_change_gets_the_carried_archive_sentence() {
    let (_origin, _work, root) = pull_request_project();
    fs::write(root.join("src.rs"), "pub fn carried() -> bool { true }\n").unwrap();
    git(&root, &["add", "src.rs"]);
    git(&root, &["commit", "-qm", "implement the carried change"]);
    // The change was shipped: its package sits in the dated archive and no
    // workspace remains under `.specsync/changes/`. The pull request diff adds
    // the archive files, so the empty workspace is the archive tip (#1191).
    let archive = root.join(".specsync/archive/changes/2026-12-19-carried-change");
    fs::create_dir_all(&archive).unwrap();
    fs::write(
        archive.join("state.json"),
        "{\"id\":\"carried-change\",\"state\":\"archived\"}\n",
    )
    .unwrap();
    git(&root, &["add", ".specsync/archive"]);
    git(
        &root,
        &["commit", "-qm", "chore(lifecycle): archive carried-change"],
    );

    let (text, passed) = gate_output(&root);
    assert!(
        passed,
        "the gate still exits 0 on a carried archive: {text}"
    );
    assert!(
        text.lines().any(|line| line == CARRIED_ARCHIVE_SENTENCE),
        "the carried-archive sentence is missing:\n{text}"
    );
    assert!(
        !text.contains("consider whether it needs a change"),
        "a pull request that carried a change must not be advised to add one:\n{text}"
    );
    assert!(
        !text.contains(ZERO_CHANGE_SENTENCE),
        "the zero-workspace advice must not fire on a carried archive:\n{text}"
    );
    assert!(!text.contains("All changes are archived"), "{text}");
    assert!(!text.contains("not finished"), "{text}");

    // Word-for-word parity with the shell producer (#1184's constraint): the
    // script carries the very same sentence as one literal.
    assert!(
        archive_readiness_script().contains(CARRIED_ARCHIVE_SENTENCE),
        "the shell producer does not carry the carried-archive sentence word for word"
    );
}

#[test]
fn a_genuine_zero_change_product_pull_request_keeps_the_existing_advice() {
    let (_origin, _work, root) = pull_request_project();
    // A docs-and-CI pull request: product-adjacent code, no change package ever
    // present — no archive additions in the diff, no active workspace.
    fs::write(root.join("NOTES.md"), "docs and CI only\n").unwrap();
    git(&root, &["add", "NOTES.md"]);
    git(&root, &["commit", "-qm", "docs only"]);

    let (text, passed) = gate_output(&root);
    assert!(passed, "the zero-change gate exits 0: {text}");
    assert!(
        text.lines().any(|line| line == ZERO_CHANGE_SENTENCE),
        "the existing zero-workspace advice must be unchanged:\n{text}"
    );
    assert!(
        !text.contains("carried and archived"),
        "a pull request with no archive additions must not get the carried sentence:\n{text}"
    );

    // The shell producer keeps the same words for this case too.
    let script = archive_readiness_script();
    assert!(
        script.contains("No SpecSync change workspace on this pull request."),
        "the shell producer lost the zero-workspace sentence"
    );
    assert!(
        script.contains(
            "consider whether it needs a change; docs and CI-only pull requests are fine."
        ),
        "the shell producer lost the zero-workspace sentence"
    );
}

/// A repository whose `main` sits on a bare `origin` and whose working tree
/// lives in a subdirectory — the shape an Action with a nested `root` input
/// reads. The gate's `git diff` runs with cwd=root and resolves pathspecs
/// against the current directory, so prefixing `rev-parse --show-prefix`
/// would look for `sub/sub/.specsync/archive/` and misreport an
/// archive-adding pull request (#1200, thread 1). The Rust producer uses the
/// plain cwd-relative path; this pins the parity against regression.
#[test]
fn a_nested_root_pull_request_that_carried_an_archive_gets_the_carried_sentence() {
    let origin_dir = TempDir::new().expect("temp origin");
    let origin = origin_dir.path().join("origin.git");
    git(
        origin_dir.path(),
        &[
            "init",
            "-q",
            "--bare",
            "-b",
            "main",
            origin.to_str().unwrap(),
        ],
    );

    let work_dir = TempDir::new().expect("temp project");
    let work = work_dir.path();
    let root = work.join("nested");
    fs::create_dir_all(&root).unwrap();
    git(work, &["init", "-q", "-b", "main"]);
    git(work, &["config", "user.email", "t@example.com"]);
    git(work, &["config", "user.name", "T"]);
    fs::write(root.join("README.md"), "# fixture\n").unwrap();
    git(work, &["add", "nested"]);
    git(work, &["commit", "-qm", "seed"]);
    git(work, &["remote", "add", "origin", origin.to_str().unwrap()]);
    git(work, &["push", "-q", "origin", "main"]);
    git(work, &["remote", "set-head", "origin", "main"]);
    git(work, &["fetch", "-q", "origin"]);
    git(work, &["checkout", "-q", "-b", "nested-carried-pr"]);

    fs::write(root.join("src.rs"), "pub fn carried() -> bool { true }\n").unwrap();
    git(work, &["add", "nested"]);
    git(work, &["commit", "-qm", "implement the carried change"]);
    let archive = root.join(".specsync/archive/changes/2026-12-20-nested-carried");
    fs::create_dir_all(&archive).unwrap();
    fs::write(
        archive.join("state.json"),
        "{\"id\":\"nested-carried\",\"state\":\"archived\"}\n",
    )
    .unwrap();
    git(work, &["add", "nested"]);
    git(
        work,
        &["commit", "-qm", "chore(lifecycle): archive nested-carried"],
    );

    // The gate runs from the nested root, the way the Action does.
    let (text, passed) = gate_output(&root);
    assert!(
        passed,
        "the gate still exits 0 on a nested carried archive: {text}"
    );
    assert!(
        text.lines().any(|line| line == CARRIED_ARCHIVE_SENTENCE),
        "the nested-root carried archive must name the carried archive:\n{text}"
    );
    assert!(
        !text.contains("consider whether it needs a change"),
        "a nested-root pull request that carried a change must not be advised to add one:\n{text}"
    );
}

/// A shallow GitHub Actions PR checkout of a non-main base (`trunk`) with no
/// `origin/HEAD`: the default-branch candidates do not resolve, so the gate
/// must fall back to the PR base ref GitHub sets as `GITHUB_BASE_REF` — and
/// only when that ref is present (#1200, thread 2). Without the fallback an
/// archive-adding pull request is silently treated as a zero-change one.
#[test]
fn a_non_main_base_ref_resolves_archive_detection_when_github_sets_it() {
    let origin_dir = TempDir::new().expect("temp origin");
    let origin = origin_dir.path().join("origin.git");
    git(
        origin_dir.path(),
        &[
            "init",
            "-q",
            "--bare",
            "-b",
            "trunk",
            origin.to_str().unwrap(),
        ],
    );

    let work_dir = TempDir::new().expect("temp project");
    let root = work_dir.path().join("project");
    fs::create_dir(&root).unwrap();
    git(&root, &["init", "-q", "-b", "trunk"]);
    git(&root, &["config", "user.email", "t@example.com"]);
    git(&root, &["config", "user.name", "T"]);
    fs::write(root.join("README.md"), "# fixture\n").unwrap();
    git(&root, &["add", "README.md"]);
    git(&root, &["commit", "-qm", "seed"]);
    git(
        &root,
        &["remote", "add", "origin", origin.to_str().unwrap()],
    );
    git(&root, &["push", "-q", "origin", "trunk"]);
    git(&root, &["fetch", "-q", "origin"]);
    // A shallow Actions checkout has no origin/HEAD; `git fetch` would
    // otherwise set it from the remote's HEAD, so delete it here. The fixture
    // then has no origin/HEAD, no origin/main, and no origin/master.
    git(&root, &["remote", "set-head", "origin", "--delete"]);
    git(&root, &["checkout", "-q", "-b", "trunk-carried-pr"]);

    fs::write(root.join("src.rs"), "pub fn carried() -> bool { true }\n").unwrap();
    git(&root, &["add", "src.rs"]);
    git(&root, &["commit", "-qm", "implement the carried change"]);
    let archive = root.join(".specsync/archive/changes/2026-12-20-trunk-carried");
    fs::create_dir_all(&archive).unwrap();
    fs::write(
        archive.join("state.json"),
        "{\"id\":\"trunk-carried\",\"state\":\"archived\"}\n",
    )
    .unwrap();
    git(&root, &["add", ".specsync/archive"]);
    git(
        &root,
        &["commit", "-qm", "chore(lifecycle): archive trunk-carried"],
    );

    // With the PR base ref GitHub Actions sets, the carried sentence fires.
    let output = specsync(&root)
        .env("GITHUB_BASE_REF", "trunk")
        .args(["change", "status"])
        .output()
        .expect("run specsync change status");
    let text = String::from_utf8_lossy(&output.stdout).to_string();
    assert!(
        output.status.success(),
        "the gate still exits 0 on a trunk-based carried archive: {text}"
    );
    assert!(
        text.lines().any(|line| line == CARRIED_ARCHIVE_SENTENCE),
        "the non-main base ref must resolve the archive detection:\n{text}"
    );
    assert!(
        !text.contains("consider whether it needs a change"),
        "a trunk-based pull request that carried a change must not be advised to add one:\n{text}"
    );

    // Without the variable nothing is provable, and the zero-change advice
    // stays: an unprovable claim gets no new sentence.
    let (text, passed) = gate_output(&root);
    assert!(passed, "the zero-change gate exits 0: {text}");
    assert!(
        text.lines().any(|line| line == ZERO_CHANGE_SENTENCE),
        "without a resolvable base ref the existing advice must stay:\n{text}"
    );
    assert!(
        !text.contains("carried and archived"),
        "an unprovable base must not produce the carried sentence:\n{text}"
    );
}

/// The corvid-agent blocking finding on #1200: after `change ship` archives
/// the change, the workspace is empty and the pull request diff adds
/// `.specsync/archive/` files, so `pull_request_sentence` returns the
/// carried-archive sentence. `change ship` must still read that as "nothing
/// left to archive" and name its ready next action — the push/wait/merge
/// guidance — instead of emitting the sentence as `next`. The existing #1191
/// tests only run `change status`, and the unit tests pass
/// `carried_archive=false`, so neither caught this.
#[test]
fn change_ship_still_names_the_merge_guidance_on_the_archive_tip() {
    let origin_dir = TempDir::new().expect("temp origin");
    let origin = origin_dir.path().join("origin.git");
    git(
        origin_dir.path(),
        &[
            "init",
            "-q",
            "--bare",
            "-b",
            "main",
            origin.to_str().unwrap(),
        ],
    );

    let work_dir = TempDir::new().expect("temp project");
    let root = work_dir.path().join("project");
    fs::create_dir(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@example.com"]);
    git(&root, &["config", "user.name", "T"]);
    fs::write(root.join("README.md"), "# fixture\n").unwrap();
    git(&root, &["add", "README.md"]);
    git(&root, &["commit", "-qm", "seed"]);
    git(
        &root,
        &["remote", "add", "origin", origin.to_str().unwrap()],
    );
    git(&root, &["push", "-q", "origin", "main"]);
    git(&root, &["remote", "set-head", "origin", "main"]);
    git(&root, &["checkout", "-q", "-b", "carried-pr"]);

    // The module owns the production source, so approve's ownership preflight
    // passes even with no spec change (#986, #956).
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(
        root.join("src/lib.rs"),
        "pub fn carried() -> bool { true }\n",
    )
    .unwrap();
    fs::create_dir_all(root.join("specs/lib")).unwrap();
    fs::write(
        root.join("specs/lib/lib.spec.md"),
        "---\nmodule: lib\nversion: 1\nstatus: stable\nfiles:\n  - src/lib.rs\n---\n\n# Lib\n\n## Purpose\n\nLibrary entry point.\n\n## Public API\n\nNone.\n\n## Invariants\n\nStable.\n\n## Behavioral Examples\n\nWorks.\n\n## Error Cases\n\nNone.\n\n## Dependencies\n\nNone.\n\n## Change Log\n\n| Date | Change |\n|------|--------|\n| 2026-01-01 | Initial |\n",
    )
    .unwrap();
    fs::create_dir_all(root.join(".specsync")).unwrap();
    fs::write(
        root.join(".specsync/sdd.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            // Version 2: a version-1 policy records the change at workflow v1,
            // and `change ship` refuses a legacy workflow.
            "version": 2,
            "enabled": true,
            "require_change_for_meaningful_files": false,
            "meaningful_paths": ["src/", ".specsync/sdd.json"],
            "ignored_paths": [".specsync/"],
            "verification_commands": [],
/// One command run against the fixture, with both streams captured: a refusal
/// may land in either, and the assertions below quote the entry from both.
struct Run {
    status: Option<i32>,
    stdout: String,
    stderr: String,
}

impl Run {
    fn text(&self) -> String {
        format!("{}{}", self.stdout, self.stderr)
    }
}

fn run(root: &Path, args: &[&str]) -> Run {
    let mut command = specsync();
    command.arg("--root").arg(root);
    command.args(args);
    let output = command.output().unwrap();
    Run {
        status: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

/// A run that must succeed, as text.
fn run_ok(root: &Path, args: &[&str]) -> String {
    let run = run(root, args);
    assert_eq!(
        run.status,
        Some(0),
        "specsync {} failed:\n{}",
        args.join(" "),
        run.text()
    );
    run.stdout
}

/// A run that must succeed, as JSON.
fn run_json_ok(root: &Path, args: &[&str]) -> Value {
    let stdout = run_ok(root, args);
    serde_json::from_str(&stdout).unwrap_or_else(|error| {
        panic!(
            "specsync {} did not return JSON ({error}):\n{stdout}",
            args.join(" ")
        )
    })
}

/// A minimal SDD project on git: one spec (`lib`) owning `src/lib.rs`, policy
/// enabled with `require_change_for_meaningful_files` as the test asks, and a
/// seed commit so a change's delivery diff has a base. The returned `TempDir`
/// must outlive the path.
fn project(require_change_for_meaningful_files: bool) -> (TempDir, PathBuf) {
    let temp = TempDir::new().unwrap();
    let root = temp.path().to_path_buf();
    git(&root, &["init", "-b", "main"]);
    git(&root, &["config", "user.email", "test@example.com"]);
    git(&root, &["config", "user.name", "Test"]);
    git(&root, &["config", "core.autocrlf", "false"]);
    fs::write(root.join("seed.txt"), "seed\n").unwrap();
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/lib.rs"), "pub fn ready() -> bool { true }\n").unwrap();
    fs::create_dir_all(root.join("specs/lib")).unwrap();
    fs::write(root.join("specs/lib/lib.spec.md"), LIB_SPEC).unwrap();
    fs::create_dir_all(root.join(".specsync")).unwrap();
    fs::write(
        root.join(".specsync/sdd.json"),
        serde_json::to_vec_pretty(&json!({
            "version": 2,
            "enabled": true,
            "require_change_for_meaningful_files": require_change_for_meaningful_files,
            "meaningful_paths": ["src/", "docs/"],
            "ignored_paths": [".specsync/"],
            "verification_commands": ["true"],
xpect("run specsync");
        assert!(
            output.status.success(),
            "specsync {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.s
    fn run(root: &Path, args: &[&str]) -> String {
        let output = specsync(root).args(args).output().expect("run specsync");
        assert!(
            output.status.success(),
            "specsync {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).to_string()
    }

    run(
        &root,
        &[
            "change",
            "new",
            "Carry a change through ship on a pull request",
    git(&root, &["add", "."]);
    git(&root, &["commit", "-m", "seed"]);
    (temp, root)
}

/// The three interview questions every lifecycle fixture answers, so the
/// approval's definition check passes and the refusal under test is the one
/// being tested, not a scaffold's.
fn answer_interview(root: &Path, id: &str) {
    for (question, answer) in [
        ("acceptance_criteria", "Affected paths are real paths"),
        ("public_contract", "no"),
        ("architecture_risk", "no"),
    ] {
        run_ok(root, &["change", "answer", id, question, answer]);
    }
}

/// Fill the adaptive artifacts with complete content, as the lifecycle
/// fixtures do: a scaffold-only artifact is refused before approval.
fn write_artifacts(root: &Path, id: &str) {
    let workspace = root.join(".specsync/changes").join(id);
    let state: Value =
        serde_json::from_str(&fs::read_to_string(workspace.join("state.json")).unwrap()).unwrap();
    for artifact in state["selected_artifacts"].as_array().unwrap() {
        let name = artifact.as_str().unwrap();
        let content = if name == "tasks" {
            "# Tasks\n\n- [x] Complete verification preparation.\n"
        } else if name == "plan" {
            SUBSTANTIVE_PLAN
        } else {
            "# Complete\n\nReviewed lifecycle evidence.\n"
        };
        fs::write(workspace.join(format!("{name}.md")), content).unwrap();
    }
}

// Verifies REQ-change-178 and REQ-cmd-change-048 (AC1, AC2, AC4, AC5) through
// the built binary.
#[test]
fn an_affected_paths_entry_that_is_not_a_path_is_refused_quoting_the_entry() {
    let (_temp, root) = project(false);

    // AC1: `change new` refuses an entry that is not an existing repo-relative
    // path, quoting the entry.
    let refused = run(
        &root,
        &[
            "--json",
            "change",
            "new",
            "Plant a prose scope",
            "--kind",
            "bug-fix",
            "--spec",
            "lib",
            "--path",
            "src/lib.rs",
            "--path",
            "update the docs",
            "--no-spec-change",
            "--rationale",
            "Internal lifecycle behavior only",
        ],
    );
    assert_ne!(
        refused.status,
        Some(0),
        "change new accepted a prose entry:\n{}",
        refused.text()
    );
    assert!(
        refused
            .text()
            .contains("affected_paths entry is not a path: 'update the docs'"),
        "the refusal quotes the entry:\n{}",
        refused.text()
    );

    // A semicolon and a parenthesis are prose too — still refused at new.
    let refused_prose = run(
        &root,
        &[
            "--json",
            "change",
            "new",
            "Plant more prose",
            "--kind",
            "bug-fix",
            "--spec",
            "lib",
            "--path",
            "docs; cleanup (later)",
            "--no-spec-change",
            "--rationale",
            "Internal lifecycle behavior only",
        ],
    );
    assert_ne!(
        refused_prose.status,
        Some(0),
        "change new accepted a semicolon-and-parenthesis entry:\n{}",
        refused_prose.text()
    );
    assert!(
        refused_prose
            .text()
            .contains("affected_paths entry is not a path: 'docs; cleanup (later)'"),
        "the refusal quotes the entry:\n{}",
        refused_prose.text()
    );

    // AC5: real files and allowed directory prefixes pass unchanged.
    let created = run_json_ok(
        &root,
        &[
            "--json",
            "change",
            "new",
            "Scope real paths",
            "--kind",
            "bug-fix",
            "--spec",
            "lib",
            "--path",
            "src/lib.rs",
            "--path",
            "src/",
            "--no-spec-change",
            "--rationale",
            "Internal lifecycle behavior only",
        ],
    );
    let id = created["change"]["id"].as_str().unwrap().to_string();
    answer_interview(&root, &id);
    write_artifacts(&root, &id);

    // The draft now holds entries `change new` would have refused — the state
    // an existing record holds until its definition is edited or re-validated
    // at ready (REQ-change-178). Plant them in state.json, the way the field
    // reports found them.
    let state_path = root.join(".specsync/changes").join(&id).join("state.json");
    let mut state: Value = serde_json::from_str(&fs::read_to_string(&state_path).unwrap()).unwrap();
    state["affected_paths"] = json!([
        "src/lib.rs",
        "update the docs and ship it",
        "docs; cleanup (later)"
    ]);
    fs::write(&state_path, serde_json::to_vec_pretty(&state).unwrap()).unwrap();

    // AC2: the pre-approval list — `change approve --dry-run`, which
    // `change ready` surfaces — names a finding quoting the entry, before any
    // approval.
    let dry = run(&root, &["change", "approve", &id, "--dry-run"]);
    assert_ne!(
        dry.status,
        Some(0),
        "the dry run would approve a prose scope:\n{}",
        dry.text()
    );
    assert!(
        dry.text()
            .contains("affected_paths entry is not a path: 'update the docs and ship it'"),
        "the dry-run finding quotes the entry:\n{}",
        dry.text()
    );

    // AC4: approve output warns the prose entries look like prose, not a path.
    assert!(
        dry.text().contains(
            "affected_paths entry looks like prose, not a path: 'update the docs and ship it'"
        ),
        "approve warns the prose entry:\n{}",
        dry.text()
    );
    assert!(
        dry.text()
            .contains("affected_paths entry looks like prose, not a path: 'docs; cleanup (later)'"),
        "approve warns the prose entry:\n{}",
        dry.text()
    );

    // The real approval walks the same checks and refuses in the same words.
    let approved = run(&root, &["change", "approve", &id, "--actor", "Scope owner"]);
    assert_ne!(
        approved.status,
        Some(0),
        "change approve accepted a prose scope:\n{}",
        approved.text()
    );
    assert!(
        approved
            .text()
            .contains("affected_paths entry is not a path: 'update the docs and ship it'"),
        "the approval refusal quotes the entry:\n{}",
        approved.text()
    );

    // AC4: check output warns too, before the check's own outcome.
    let checked = run(&root, &["change", "check", &id]);
    assert!(
        checked.text().contains(
            "affected_paths entry looks like prose, not a path: 'update the docs and ship it'"
        ),
        "check warns the prose entry:\n{}",
        checked.text()
    );
}

// Verifies REQ-cmd-change-049 (AC3) through the built binary: ship-status runs
// the same meaningful-paths coverage comparison `change audit --strict` runs.
#[test]
fn ship_status_names_uncovered_meaningful_paths_as_a_blocker_and_exits_1() {
    let (_temp, root) = project(true);

    // The change scopes only src/lib.rs; the policy requires a change for
    // meaningful files, so audit's comparison governs readiness.
    let created = run_json_ok(
        &root,
        &[
            "--json",
            "change",
            "new",
            "Tune the ready flag",
pect("read changes")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .next()
        .expect("exactly one change workspace");

    for (question, answer) in [
        (
            "acceptance_criteria",
            "The archive tip keeps the me            "Internal lifecycle behavior only",
        ],
    );
    let changes = root.join(".specsync/changes");
    let id = fs::read_dir(&changes)
        .expect("read changes")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .next()
        .expect("exactly one change workspace");

    for (question, answer) in [
        (
            "acceptance_criteria",
            "The archive tip keeps the merge guidance",
        ),
        ("public_contract", "no"),
        ("architecture_risk", "no"),
        ("constraints", "none"),
    ] {
        run(&root, &["change", "answer", &id, question, answer]);
    }
    // Fill whatever artifacts the adaptive interview selected; approval
    // refuses on any scaffold left incomplete.
    let workspace = changes.join(&id);
    for entry in fs::read_dir(&workspace).expect("read workspace") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) == Some("md")
            && path.file_name().and_then(|n| n.to_str()) != Some("change.md")
        {
            let artifact = path.file_stem().unwrap().to_string_lossy().to_string();
            fs::write(
                &path,
                format!(
                    "---\nchange: {id}\nartifact: {artifact}\n---\n\n# {artifact}\n\nThe carried change ships on this pull request.\n"
                ),
            )
            .unwrap();
        }
    }
    run(&root, &["change", "approve", &id, "--actor", "Reviewer"]);
    run(&root, &["change", "start", &id]);
    git(&root, &["add", "--all"]);
    git(&root, &["commit", "-qm", "implement"]);
    run(&root, &["change", "check", &id, "--commit"]);
    run(
            "The flag is internal and no contract describes it",
        ],
    );
    let id = created["change"]["id"].as_str().unwrap().to_string();
    answer_interview(&root, &id);
    write_artifacts(&root, &id);
    run_ok(&root, &["change", "approve", &id, "--actor", "Scope owner"]);
    run_ok(&root, &["change", "start", &id]);

    // The delivery now carries a second meaningful path the change never
    // declared: a docs file under the meaningful `docs/` prefix.
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::write(
        root.join("docs/NOTES.md"),
        "# Notes\n\nThe ready flag was tuned.\n",
    )
    .unwrap();
    fs::write(
        root.join("src/lib.rs"),
        "pub fn ready() -> bool { false }\n",
    )
    .unwrap();
    git(&root, &["add", "."]);
    git(&root, &["commit", "-m", "tune the flag and note it"]);

    run_ok(&root, &["change", "check", &id, "--commit"]);
    run_ok(
sync change ship");
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    assert!(
        output.status.success(),
        "change ship must finalize the carried change: {stdout}{}",
        String::from_utf8_lossy(            "Independent",
            "--verdict",
            "pass",
        ],
    );

    // The ship itself: no --push and no --wait, so the ready next action is
    // the push/wait/merge guidance, on the archive tip of a carried PR.
    let output = specsync(&root)
        .args(["--json", "change", "ship", &id])
        .output()
        .expect("run specsync change ship");
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    assert!(
        output.status.success(),
        "change ship must finalize the carried change: {stdout}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value =
        serde_json::from_str(&stdout).expect("ship prints one JSON document");
    assert_eq!(
        report["next"].as_str(),
        Some("Push this archive, wait until the checks are green, then merge the pull request."),
        "the post-ship Next guidance must survive the carried-archive sentence: {stdout}"
    );
    assert!(
        !stdout.contains(CARRIED_ARCHIVE_SENTENCE),
        "the carried sentence must not replace the ship next action: {stdout}"
    );
    assert!(
        root.join(".specsync/archive/changes").is_dir(),
        "the change must be archived on the tip: {stdout}"
            "Independent reviewer",
        ],
    );

    // AC3: ship-status runs audit's meaningful-paths coverage comparison. The
    // uncovered path is a blocker, `ready_to_finalize` is false, and the
    // command exits 1 — in audit's own words.
    let blocked = run(&root, &["--json", "change", "ship-status", &id]);
    assert_eq!(
        blocked.status,
        Some(1),
        "a ship-status with a coverage blocker exits 1:\n{}",
        blocked.text()
    );
    let report: Value = serde_json::from_str(&blocked.stdout).unwrap();
    assert_eq!(
        report["ready_to_finalize"],
        json!(false),
        "the uncovered change is not ready:\n{report}"
    );
    let coverage = report["blockers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|blocker| {
            blocker.as_str().is_some_and(|text| {
                text.contains("meaningful changed paths are not covered by an active change")
            })
        })
        .unwrap_or_else(|| panic!("ship-status names audit's coverage sentence:\n{report}"))
        .as_str()
        .unwrap()
        .to_string();
    assert!(
        coverage.contains("docs/NOTES.md"),
        "the blocker quotes the uncovered path:\n{coverage}"
    );

    // The recovery: rescope to cover the note, re-verify, re-review — then
    // ship-status reports ready as before, with no coverage blocker.
    run_ok(
        &root,
        &[
            "change",
            "send-back",
            &id,
            "--actor",
            "Scope owner",
            "--reason",
            "cover the delivery's docs note",
        ],
    );
    run_ok(
        &root,
        &[
            "change",
            "answer",
            &id,
            "affected_paths",
            "src/lib.rs,docs/NOTES.md",
        ],
    );
    run_ok(&root, &["change", "answer", &id, "constraints", "none"]);
    write_artifacts(&root, &id);
    run_ok(&root, &["change", "approve", &id, "--actor", "Scope owner"]);
    run_ok(&root, &["change", "check", &id, "--commit"]);
    run_ok(
        &root,
        &[
            "change",
            "review",
            &id,
            "--reviewer",
            "Independent reviewer",
        ],
    );

    let ready = run_json_ok(&root, &["--json", "change", "ship-status", &id]);
    assert_eq!(
        ready["ready_to_finalize"],
        json!(true),
        "the covered change reports ready:\n{ready}"
    );
    assert!(
        ready["blockers"]
            .as_array()
            .unwrap()
            .iter()
            .all(|blocker| !blocker
                .as_str()
                .is_some_and(|text| { text.contains("not covered by an active change") })),
        "no coverage blocker remains:\n{ready}"
