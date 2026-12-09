//! #1164, REQ-cmd-change-046: with two changes open, `change ship` archives the earlier one
//! first and refuses the later one. `change ship-status` used to call that later change ready
//! and name `change ship <later>`, including before a review was recorded. The review then went
//! stale as soon as the earlier change was archived.
//!
//! This drives the built binary. On the unfixed command the later change's ship-status exits 0
//! both before its review and after the review that would otherwise make it ready to finalize.

use super::helpers::specsync;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;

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
        String::from_utf8_lossy(&output.stderr)
    );
}

fn run(root: &Path, args: &[&str]) -> Output {
    specsync()
        .env_remove("GITHUB_TOKEN")
        .env_remove("GH_TOKEN")
        .env("SPECSYNC_SHIP_LOCAL_GUIDANCE", "1")
        .args(["--root", root.to_str().unwrap()])
        .args(args)
        .output()
        .unwrap()
}

fn run_ok(root: &Path, args: &[&str]) -> String {
    let output = run(root, args);
    assert!(
        output.status.success(),
        "specsync {} failed:\n{}{}",
        args.join(" "),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn printed(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// A documentation change, approved, with its file edited. Not checked yet.
fn open_note(root: &Path, description: &str, path: &str) -> String {
    let created = run_ok(
        root,
        &[
            "--json",
            "change",
            "new",
            description,
            "--kind",
            "documentation",
            "--path",
            path,
            "--no-spec-change",
            "--rationale",
            "Documentation only; no canonical spec changes",
        ],
    );
    let created: Value = serde_json::from_str(&created).unwrap();
    let id = created["change"]["id"].as_str().unwrap().to_string();
    for (question, answer) in [
        ("acceptance_criteria", "The note describes the guide"),
        ("public_contract", "no"),
        ("architecture_risk", "no"),
    ] {
        run_ok(root, &["change", "answer", &id, question, answer]);
    }
    let status: Value =
        serde_json::from_str(&run_ok(root, &["--json", "change", "status", &id])).unwrap();
    if status["questions"].as_array().is_some_and(|questions| {
        questions
            .iter()
            .any(|question| question["id"] == "constraints")
    }) {
        run_ok(root, &["change", "answer", &id, "constraints", "none"]);
    }
    let workspace = root.join(".specsync/changes").join(&id);
    let state: Value =
        serde_json::from_str(&fs::read_to_string(workspace.join("state.json")).unwrap()).unwrap();
    for artifact in state["selected_artifacts"].as_array().unwrap() {
        let name = artifact.as_str().unwrap();
        let body = if name == "tasks" {
            format!("# Tasks\n\n- [x] Write {path}.\n")
        } else {
            format!("# Complete\n\n{path} documents the guide.\n")
        };
        fs::write(workspace.join(format!("{name}.md")), body).unwrap();
    }
    fs::write(root.join(path), format!("{path} documents the guide.\n")).unwrap();
    run_ok(root, &["change", "approve", &id, "--actor", "Scope owner"]);
    id
}

fn ship_status(root: &Path, id: &str) -> (Value, i32, Output) {
    let output = run(root, &["--json", "change", "ship-status", id]);
    let document = serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "ship-status prints one document ({error}): {}",
            printed(&output)
        )
    });
    (document, output.status.code().unwrap_or(-1), output)
}

fn ship_refusal(root: &Path, id: &str) -> String {
    let output = run(root, &["--json", "change", "ship", id, "--dry-run"]);
    assert!(
        !output.status.success(),
        "ship --dry-run refuses {id}: {}",
        printed(&output)
    );
    let document: Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "ship --json prints one document ({error}): {}",
            printed(&output)
        )
    });
    document["error"]
        .as_str()
        .unwrap_or_else(|| panic!("ship refusal is one sentence: {document}"))
        .to_string()
}

/// The command the archive sentence tells the operator to run.
fn command_in_sentence(sentence: &str) -> &str {
    sentence
        .split("Run `")
        .nth(1)
        .unwrap_or_else(|| panic!("archive sentence names one command: {sentence}"))
        .trim_end_matches(['.', '`'])
}

fn assert_blocked_on_the_earlier_change(root: &Path, later: &str, earlier: &str, when: &str) {
    let sentence = ship_refusal(root, later);
    assert!(
        sentence.contains(&format!("Archive `{earlier}` first")),
        "{when}: ship refuses by naming {earlier}: {sentence}"
    );
    let command = command_in_sentence(&sentence);
    assert!(
        command.contains(earlier) && !command.contains(later),
        "{when}: the sentence's command points at {earlier}, not {later}: {command}"
    );

    let (report, code, _) = ship_status(root, later);
    assert_eq!(
        code, 1,
        "{when}: ship-status exits 1 while ship refuses ({code}): {report}"
    );
    assert_eq!(report["ready_to_finalize"], false, "{when}: {report}");
    let blockers = report["blockers"].as_array().expect("blockers");
    assert!(
        blockers
            .iter()
            .any(|blocker| blocker.as_str() == Some(sentence.as_str())),
        "{when}: a blocker is the sentence ship prints:\n{sentence}\n---\n{report}"
    );
    assert_eq!(
        report["ship_next"],
        format!("run `{command}`"),
        "{when}: Next points at the earlier change: {report}"
    );

    let text = run(root, &["change", "ship-status", later]);
    assert_eq!(
        text.status.code(),
        Some(1),
        "{when}: text ship-status exits 1:\n{}",
        printed(&text)
    );
    let text_out = String::from_utf8_lossy(&text.stdout);
    let next = text_out
        .lines()
        .find(|line| line.trim_start().starts_with("Next:"))
        .unwrap_or_else(|| panic!("{when}: ship-status prints Next:\n{text_out}"));
    assert!(
        next.contains(earlier) && !next.contains(&format!("change ship {later}")),
        "{when}: Next points at {earlier}:\n{next}"
    );
    assert!(
        !next.contains(&format!("change review {later}")),
        "{when}: Next does not record a review for {later}:\n{next}"
    );
    assert!(
        text_out.contains("not ready") && !text_out.contains("ready to finalize"),
        "{when}: the report does not call the change ready:\n{text_out}"
    );
}

#[test]
fn ship_status_names_the_change_ship_would_archive_first() {
    let temp = TempDir::new().unwrap();
    let root = temp.path().to_path_buf();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "test@example.com"]);
    git(&root, &["config", "user.name", "Test"]);
    fs::write(root.join("ALPHA.md"), "alpha\n").unwrap();
    fs::write(root.join("ZEBRA.md"), "zebra\n").unwrap();
    git(&root, &["add", "ALPHA.md", "ZEBRA.md"]);
    git(&root, &["commit", "-q", "-m", "seed"]);
    run_ok(&root, &["init"]);
    git(&root, &["add", "--all"]);
    git(&root, &["commit", "-q", "-m", "init specsync"]);

    let earlier = open_note(&root, "Alpha guide note", "ALPHA.md");
    run_ok(&root, &["change", "check", &earlier, "--commit"]);
    let later = open_note(&root, "Zebra guide note", "ZEBRA.md");
    run_ok(&root, &["change", "check", &later, "--commit"]);
    assert!(
        earlier < later,
        "the fixture's archive order is by id when both are verifying: {earlier} then {later}"
    );

    // Before a review is recorded, ship already refuses the later change. ship-status used to
    // exit 0 and name `change review` for it.
    assert_blocked_on_the_earlier_change(&root, &later, &earlier, "before review");

    run_ok(
        &root,
        &["change", "review", &later, "--reviewer", "Reviewer"],
    );
    let (ready, code, _) = ship_status(&root, &later);
    assert_eq!(
        ready["state"], "verifying",
        "the later change is still open: {ready}"
    );
    // The unfixed report exits 0 here, with ready_to_finalize and Next: change ship <later>.
    assert_ne!(
        code, 0,
        "ship-status must not exit 0 for a change ship refuses: {ready}"
    );
    assert_blocked_on_the_earlier_change(&root, &later, &earlier, "after review");

    let (first, _, _) = ship_status(&root, &earlier);
    let blockers = first["blockers"].to_string();
    assert!(
        !blockers.contains(&format!("Archive `{earlier}` first")),
        "the change that has to be archived first is not told to wait for itself: {first}"
    );

    // Keep the temp dir alive until the assertions above have read it.
    let _hold: PathBuf = root;
    let _temp = temp;
}
