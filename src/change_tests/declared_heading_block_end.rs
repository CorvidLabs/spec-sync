// Issue #1203: a requirement body may carry its own `###` heading, usually
// `### Acceptance Criteria`. The canonical block used to end at that heading, so the check never
// saw the written block as applied, wrote it again on every run, and left the old criteria behind
// it each time. The block now runs through a heading the item itself declares, so what is written
// is read back whole (REQ-change-declared-heading-block-001).

mod declared_heading_block_end {
    use super::*;

const BASE_BODY: &str = "The system SHALL keep one session per user.\n\n### Acceptance Criteria\n\n- One session per user.\n- A session expires after one day.";

const CHANGED_BODY: &str = "The system SHALL keep exactly one session per user.\n\n### Acceptance Criteria\n\n- One session per user.\n- A session expires after one day.";

const CRITERIA: &str = "### Acceptance Criteria\n\n- One session per user.\n- A session expires after one day.\n";

fn requirements_with(blocks: &str) -> String {
    format!("---\nspec: auth.spec.md\n---\n\n# Requirements\n\n{blocks}")
}

fn delta(operation: &str, body: &str) -> String {
    format!("## {operation}\n\n### REQUIREMENT REQ-auth-001\n\n{body}\n")
}

fn item(operation: DeltaOperation, body: &str) -> DeltaItem {
    DeltaItem {
        operation,
        target: DeltaTarget::Requirement,
        key: "REQ-auth-001".into(),
        content: body.into(),
    }
}

fn modify(source: &str, body: &str) -> String {
    apply_markdown_block(source, "### ", "REQ-auth-001", body, DeltaOperation::Modified).unwrap()
}

fn copies(text: &str) -> usize {
    text.matches("### Acceptance Criteria").count()
}

/// The reported run: checking the same change again and again writes the criteria once.
#[test]
fn repeated_checks_write_declared_criteria_once() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let record = completed_section_only_current_record(root, &delta("MODIFIED", CHANGED_BODY));
    let base = requirements_with(&format!(
        "### REQ-auth-001\n\n{BASE_BODY}\n\n### REQ-auth-002\n\nThe system SHALL log sign-ins.\n\n{CRITERIA}"
    ));
    fs::write(requirements_path(root), &base).unwrap();
    approve_definition(root, &record.id, Some("Scope owner".into()), None).unwrap();

    materialize_change_deltas(root, &record.id).unwrap();
    let written = fs::read_to_string(requirements_path(root)).unwrap();
    assert_eq!(written, base.replace(BASE_BODY, CHANGED_BODY));

    for run in 0..3 {
        materialize_change_deltas(root, &record.id).unwrap();
        assert_eq!(
            fs::read_to_string(requirements_path(root)).unwrap(),
            written,
            "run {run}"
        );
    }
}

/// An ADDED requirement of the same shape converges instead of refusing its own text.
#[test]
fn an_added_requirement_with_declared_criteria_converges() {
    let source = requirements_with("### REQ-auth-002\n\nThe system SHALL log sign-ins.\n");
    let add = |source: &str| {
        apply_markdown_block(source, "### ", "REQ-auth-001", BASE_BODY, DeltaOperation::Added)
    };
    let written = add(&source).unwrap();
    assert_eq!(copies(&written), 1);
    assert_eq!(add(&written).unwrap(), written);
    assert!(delta_item_is_applied("", &written, &item(DeltaOperation::Added, BASE_BODY)));
}

/// Copies an earlier SpecSync left behind are folded back into one.
#[test]
fn copies_left_by_earlier_checks_are_folded_into_one() {
    let repeated = format!("{CRITERIA}\n").repeat(5);
    let source = requirements_with(&format!(
        "### REQ-auth-001\n\n{BASE_BODY}\n\n{repeated}### REQ-auth-002\n\nThe system SHALL log sign-ins.\n\n{CRITERIA}"
    ));
    assert_eq!(copies(&source), 7);

    let written = modify(&source, CHANGED_BODY);
    assert_eq!(
        written,
        requirements_with(&format!(
            "### REQ-auth-001\n\n{CHANGED_BODY}\n\n### REQ-auth-002\n\nThe system SHALL log sign-ins.\n\n{CRITERIA}"
        ))
    );
}

/// A heading the item does not declare still ends the block, so text beside it is never replaced.
#[test]
fn a_heading_the_item_does_not_declare_still_ends_the_block() {
    let notes = "### Notes\n\nA person wrote this.\n\n## Appendix\n\nAnd this.\n";
    let source = requirements_with(&format!("### REQ-auth-001\n\n{BASE_BODY}\n\n{notes}"));
    let written = modify(&source, CHANGED_BODY);
    assert!(written.ends_with(notes), "{written}");
    assert_eq!(copies(&written), 1);

    // Without a heading of its own, an item reads the block exactly as before.
    let plain = modify(&source, "The system SHALL keep exactly one session per user.");
    assert!(plain.ends_with(notes), "{plain}");
    assert_eq!(copies(&plain), 1);
}

/// Another requirement always ends the block, and a heading inside a code fence declares nothing.
#[test]
fn a_requirement_heading_and_a_fenced_heading_are_not_declared() {
    let body = "The system SHALL print this.\n\n```markdown\n### Notes\n```\n\n### REQ-auth-002\n\nSee it.";
    let source = requirements_with(
        "### REQ-auth-001\n\nOld.\n\n### Notes\n\nKept.\n\n### REQ-auth-002\n\nThe system SHALL log sign-ins.\n",
    );
    let range = markdown_block_range(&source, "### REQ-auth-001", 3, body).unwrap();
    assert_eq!(&source[range], "### REQ-auth-001\n\nOld.\n\n");
}

/// The approval-time base covers the criteria, so an edit to them alone is seen.
#[test]
fn the_approved_base_covers_declared_criteria() {
    let item = item(DeltaOperation::Modified, CHANGED_BODY);
    let source = requirements_with(&format!("### REQ-auth-001\n\n{BASE_BODY}\n"));
    let edited = source.replace("after one day", "after twelve hours");
    assert_ne!(
        canonical_block_digest("auth", "", &source, &item),
        canonical_block_digest("auth", "", &edited, &item)
    );
}

/// The base an earlier SpecSync recorded: it digested the block only up to its own heading.
fn earlier_base(source: &str, item: &DeltaItem) -> String {
    let cut = markdown_block_range(source, "### REQ-auth-001", 3, "").unwrap();
    item_block_digest("auth", item, &source[cut])
}

/// A change an earlier SpecSync approved is not asked for another approval, whether it has been
/// written yet or not, and the copies that version left behind are its own text.
#[test]
fn a_change_approved_by_an_earlier_version_goes_on() {
    let item = item(DeltaOperation::Modified, CHANGED_BODY);
    let base = requirements_with(&format!("### REQ-auth-001\n\n{BASE_BODY}\n"));
    let recorded = earlier_base(&base, &item);
    let moved = |source: &str| canonical_block_moved("auth", "", source, &item, &recorded);
    assert_ne!(recorded, canonical_block_digest("auth", "", &base, &item));
    assert!(!moved(&base), "not written yet");

    for copies in [0, 1, 4] {
        let repeated = format!("\n{CRITERIA}").repeat(copies);
        let written = requirements_with(&format!("### REQ-auth-001\n\n{CHANGED_BODY}\n{repeated}"));
        assert!(!moved(&written), "{copies} copies");
        assert!(!moved(&written.replace('\n', "\r\n")), "{copies} copies with CRLF");
    }
}

/// Text that is not the change's own, in the requirement or in one of the copies, still counts as
/// moved.
#[test]
fn an_edit_among_the_copies_is_still_seen() {
    let item = item(DeltaOperation::Modified, CHANGED_BODY);
    let base = requirements_with(&format!("### REQ-auth-001\n\n{BASE_BODY}\n"));
    let recorded = canonical_block_digest("auth", "", &base, &item);
    for edited in [
        format!("{CHANGED_BODY}\n\n{CRITERIA}- A person added this.\n"),
        format!("{CHANGED_BODY}\n\n{}", CRITERIA.replace("one day", "twelve hours")),
        CHANGED_BODY.replace("exactly", "at most"),
    ] {
        let source = requirements_with(&format!("### REQ-auth-001\n\n{edited}"));
        assert!(
            canonical_block_moved("auth", "", &source, &item, &recorded),
            "{edited}"
        );
    }
}

/// Criteria somebody adds after approval, under the heading the delta also adds, are never written
/// over.
#[test]
fn criteria_added_since_approval_are_not_overwritten() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let record = completed_section_only_current_record(root, &delta("MODIFIED", CHANGED_BODY));
    let base = requirements_with("### REQ-auth-001\n\nThe system SHALL keep one session per user.\n");
    fs::write(requirements_path(root), &base).unwrap();
    approve_definition(root, &record.id, Some("Scope owner".into()), None).unwrap();
    let edited = format!("{base}\n### Acceptance Criteria\n\n- A person added this.\n");
    fs::write(requirements_path(root), &edited).unwrap();

    let error = materialize_change_deltas(root, &record.id).unwrap_err();

    assert!(error.contains("A person added this."), "{error}");
    assert_eq!(fs::read_to_string(requirements_path(root)).unwrap(), edited);
}

/// A rebase onto main's edit keeps the criteria in the proposed body, once.
#[test]
fn a_proposed_rebase_keeps_declared_criteria() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let git = git_in(root);
    git(&["init", "-b", "main"]);
    git(&["config", "user.email", "test@example.com"]);
    git(&["config", "user.name", "Test"]);
    let record = completed_section_only_current_record(root, &delta("MODIFIED", CHANGED_BODY));
    fs::write(
        requirements_path(root),
        requirements_with(&format!("### REQ-auth-001\n\n{BASE_BODY}\n")),
    )
    .unwrap();
    let record = approve_definition(root, &record.id, Some("Scope owner".into()), None).unwrap();
    git(&["add", "--all"]);
    git(&["commit", "-m", "approved against the base"]);
    let origin = root.join(".git/test-origin.git");
    git(&["init", "-q", "--bare", "-b", "main", origin.to_str().unwrap()]);
    git(&["remote", "add", "origin", origin.to_str().unwrap()]);
    edit_requirements(root, "after one day.", "after twelve hours.");
    git(&["add", "--all"]);
    git(&["commit", "-m", "main edits the criteria"]);
    git(&["push", "-q", "origin", "main"]);

    let merged = CHANGED_BODY.replace("after one day.", "after twelve hours.");
    assert_proposed(root, &record, &merged, "declared criteria");
    let delta = fs::read_to_string(delta_path(root, &record, "auth")).unwrap();
    assert_eq!(copies(&delta), 1, "{delta}");
    approve_and_apply(root, &record, &merged, "declared criteria");
    let written = fs::read_to_string(requirements_path(root)).unwrap();
    assert_eq!(copies(&written), 1, "{written}");
}
}
