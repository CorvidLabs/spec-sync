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
use std::path::PathBuf;
use tempfile::TempDir;

/// The ignore set this repository's `.specsync/sdd.json` gives verification —
/// and, since REQ-cmd-change-050, review: Chough's own record folders.
const CHOUGH_RECORDS: [&str; 3] = [".chough/archive/", ".chough/bugs/", ".chough/sessions/"];

/// The binary under the same environment hygiene `tests/integration/helpers.rs`
/// gives it: no inherited GitHub or SpecSync state, and the tool's own cache and
/// state folders pointed into the system temporary directory so no test writes
/// into the cache folder of whoever runs the suite.
fn specsync() -> Command {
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
        let mut cmd = specsync();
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
