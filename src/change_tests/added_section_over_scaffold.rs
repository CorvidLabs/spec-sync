// Issue #1198: `specsync scaffold` writes every required section as template text, so on a new
// module an `## ADDED` section always met a block that was already there and was refused, one
// section per run, and only after a person had approved the delta. Template text nobody has edited
// is now replaced, and a section somebody wrote is refused with every other such block, at
// approval (REQ-change-added-over-scaffold-001).

mod added_section_over_scaffold {
    use super::*;

const PURPOSE: &str = "The auth module signs people in.";
const API: &str = "| Export | Description |\n|--------|-------------|\n| `auth` | Signs a person in. |";
const INVARIANTS: &str = "1. A session belongs to one person.";

/// A module as `specsync scaffold` leaves it: the generated spec, with its export table filled
/// from the source, and no requirements of its own yet.
fn scaffolded_record(root: &Path, delta: &str) -> ChangeRecord {
    let record = completed_section_only_current_record(root, delta);
    fs::write(root.join("src/auth.rs"), "pub fn auth() {}\n").unwrap();
    let config = crate::config::load_config(root);
    let spec = crate::generator::generate_spec(
        "auth",
        &[root.join("src/auth.rs").to_string_lossy().into_owned()],
        root,
        &root.join("specs"),
        &config,
    );
    assert!(spec.contains("| `auth` | Document the export"), "{spec}");
    fs::write(spec_path(root), spec).unwrap();
    record
}

fn spec_path(root: &Path) -> PathBuf {
    root.join("specs/auth/auth.spec.md")
}

fn read_spec(root: &Path) -> String {
    fs::read_to_string(spec_path(root)).unwrap()
}

fn edit_spec(root: &Path, from: &str, to: &str) {
    let text = read_spec(root);
    let edited = text.replacen(from, to, 1);
    assert_ne!(edited, text, "the fixture edit must apply");
    fs::write(spec_path(root), edited).unwrap();
}

fn added(sections: &[(&str, &str)]) -> String {
    let items: String = sections
        .iter()
        .map(|(name, body)| format!("\n### SPEC SECTION {name}\n\n{body}\n"))
        .collect();
    format!("## ADDED\n{items}")
}

fn contract() -> String {
    added(&[("Purpose", PURPOSE), ("Public API", API), ("Invariants", INVARIANTS)])
}

fn approve(root: &Path, record: &ChangeRecord) -> Result<ChangeRecord, String> {
    approve_definition(root, &record.id, Some("Scope owner".into()), None)
}

/// The reported run: the contract of a freshly scaffolded module, written as ADDED sections.
#[test]
fn added_sections_replace_untouched_scaffold_text() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let record = scaffolded_record(root, &contract());
    approve(root, &record).unwrap();

    materialize_change_deltas(root, &record.id).unwrap();

    let written = read_spec(root);
    for (heading, body) in [
        ("## Purpose", PURPOSE),
        ("## Public API", API),
        ("## Invariants", INVARIANTS),
    ] {
        assert_eq!(written.matches(&format!("{heading}\n")).count(), 1, "{written}");
        assert!(written.contains(&format!("{heading}\n\n{body}\n\n## ")), "{written}");
    }
    assert!(!written.contains("Document this module's responsibility"), "{written}");
    assert!(!written.contains("Document the export's responsibility"), "{written}");
    assert!(written.contains("### Scenario: Core behavior"), "an undeclared section stays: {written}");

    materialize_change_deltas(root, &record.id).unwrap();
    assert_eq!(read_spec(root), written, "a second check changes nothing");
}

/// Sections people wrote are never replaced, and approval names all of them at once.
#[test]
fn approval_names_every_written_section_an_added_item_meets() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let record = scaffolded_record(root, &contract());
    edit_spec(root, "Document this module's responsibility", "A person wrote this. Document this module's responsibility");
    edit_spec(root, "| `auth` | Document the export's responsibility and caller-visible behavior. |", "| `auth` | Written by a person. |");
    let before = read_spec(root);
    let ledger = change_dir(root, &record.id).join("approvals.json");
    let approvals = fs::read_to_string(&ledger).ok();

    let error = approve(root, &record).unwrap_err();

    assert!(
        error.contains("`Purpose`") && error.contains("`Public API`") && error.contains("## MODIFIED"),
        "{error}"
    );
    assert!(!error.contains("`Invariants`"), "template text is not a collision: {error}");
    assert_eq!(read_spec(root), before);
    assert_eq!(
        fs::read_to_string(&ledger).ok(),
        approvals,
        "no approval is spent on it"
    );
}

/// A section written between approval and the check is refused there too, all of them together.
#[test]
fn the_check_names_every_section_written_since_approval() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let record = scaffolded_record(root, &contract());
    approve(root, &record).unwrap();
    edit_spec(root, "Document this module's responsibility", "Written since.");
    edit_spec(root, "Define an invariant that must", "Every caller must");
    let before = read_spec(root);

    let error = materialize_change_deltas(root, &record.id).unwrap_err();

    assert!(error.contains("`Purpose`, `Invariants`"), "{error}");
    assert_eq!(read_spec(root), before);
}

/// A change sent back after it filled a section in, whose new scope drops that section, is told the
/// template text to put back: taking the block out would take a required section out of the spec.
#[test]
fn a_dropped_section_is_restored_to_its_template_text() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let git = git_in(root);
    git(&["init", "-b", "main"]);
    git(&["config", "user.email", "test@example.com"]);
    git(&["config", "user.name", "Test"]);
    let record = scaffolded_record(root, &contract());
    git(&["add", "--all"]);
    git(&["commit", "-q", "-m", "scaffolded"]);
    approve(root, &record).unwrap();
    materialize_change_deltas(root, &record.id).unwrap();

    let sent = send_back_change(root, &record.id, "Scope owner".into(), "too wide".into()).unwrap();
    let purpose = sent
        .audit
        .applied_items
        .iter()
        .find(|item| item.key == "Purpose")
        .unwrap();
    assert!(
        purpose
            .previous_content
            .as_deref()
            .is_some_and(|text| text.starts_with("Document this module's responsibility")),
        "{purpose:?}"
    );

    fs::write(
        delta_path(root, &record, "auth"),
        added(&[("Public API", API), ("Invariants", INVARIANTS)]),
    )
    .unwrap();
    let record = load_change(root, &record.id).unwrap();
    let error = ensure_no_orphaned_applied_text(root, &record).unwrap_err();
    assert!(
        error.contains("section `Purpose`, which it filled in: restore the template text")
            && error.contains("Document this module's responsibility"),
        "{error}"
    );
}

/// A section with a heading and nothing under it holds nothing to lose.
#[test]
fn an_empty_section_is_filled_by_an_added_item() {
    let source = "# Auth\n\n## Notes\n\n## Purpose\n\nAuth.\n";
    let written = apply_markdown_block(source, "## ", "Notes", "A note.", DeltaOperation::Added).unwrap();
    assert_eq!(written, "# Auth\n\n## Notes\n\nA note.\n\n## Purpose\n\nAuth.\n");
}

/// Template text under a requirement's heading is still that requirement's own text.
#[test]
fn a_requirement_is_never_replaced_as_template_text() {
    let source = "# Requirements\n\n### REQ-auth-001\n\nDocument this module's responsibility, inputs, outputs, and ownership boundaries.\n";
    let error = apply_markdown_block(source, "### ", "REQ-auth-001", "The system SHALL work.", DeltaOperation::Added).unwrap_err();
    assert!(error.contains("cannot add existing block `REQ-auth-001`"), "{error}");
}
}
