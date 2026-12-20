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

struct ReviewStalenessFixture {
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
        String::from_utf8_lossy(&output.stderr)
    );
}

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
