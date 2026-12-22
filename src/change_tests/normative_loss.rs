// REQ-change-normative-loss-001: a modified or removed requirement must not drop a SHALL
// sentence or an acceptance-criterion bullet unless the check is given the definition
// approval's digest.

const KEPT_REQUIREMENTS: &str = "---\nspec: auth.spec.md\n---\n\n# Requirements\n\n### REQ-auth-001: Sessions\n\nThe system SHALL keep one session per user. The system SHALL log the actor.\n\nAcceptance Criteria\n- One session per user.\n- The actor is logged.\n";

const DROPPING_DELTA: &str = "## MODIFIED\n\n### REQUIREMENT REQ-auth-001\n\nThe system SHALL keep one session per user.\n\nAcceptance Criteria\n- One session per user.\n";

fn approved_loss(root: &Path, requirements: &str, delta: &str) -> ChangeRecord {
    let record = completed_section_only_current_record(root, delta);
    fs::write(requirements_path(root), requirements).unwrap();
    approve_definition(root, &record.id, Some("Scope owner".into()), None).unwrap()
}

fn approval_digest(root: &Path, record: &ChangeRecord) -> String {
    load_approvals(root, record)
        .unwrap()
        .approvals
        .iter()
        .rev()
        .find(|approval| approval.gate == "definition")
        .unwrap()
        .digest
        .clone()
}

#[test]
fn a_modified_requirement_that_drops_a_shall_sentence_and_a_bullet_is_refused() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let record = approved_loss(root, KEPT_REQUIREMENTS, DROPPING_DELTA);
    let before = fs::read_to_string(requirements_path(root)).unwrap();

    let error = materialize_change_deltas(root, &record.id).unwrap_err();

    assert!(error.contains("REQ-auth-001"), "{error}");
    assert!(error.contains("requirements.md"), "{error}");
    assert!(error.contains("The system SHALL log the actor."), "{error}");
    assert!(error.contains("The actor is logged."), "{error}");
    assert!(error.contains(&format!(
        "specsync change check {} --allow-loss",
        record.id
    )), "{error}");
    assert_eq!(fs::read_to_string(requirements_path(root)).unwrap(), before);
}

#[test]
fn allow_loss_accepts_the_definition_digest_and_its_twelve_character_prefix() {
    for prefix in [false, true] {
        let temp = TempDir::new().unwrap();
        let root = temp.path();
        let record = approved_loss(root, KEPT_REQUIREMENTS, DROPPING_DELTA);
        let digest = approval_digest(root, &record);
        let given = if prefix { digest[..12].to_string() } else { digest };
        materialize_change_deltas_allowing_loss(root, &record.id, &given).unwrap();
        let requirements = fs::read_to_string(requirements_path(root)).unwrap();
        assert!(!requirements.contains("SHALL log the actor"), "{requirements}");
        assert!(requirements.contains("SHALL keep one session"), "{requirements}");
    }
}

#[test]
fn a_short_or_different_digest_does_not_allow_the_loss() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let record = approved_loss(root, KEPT_REQUIREMENTS, DROPPING_DELTA);
    let digest = approval_digest(root, &record);
    let before = fs::read_to_string(requirements_path(root)).unwrap();
    for given in [digest[..11].to_string(), "0123456789ab".to_string()] {
        let error = materialize_change_deltas_allowing_loss(root, &record.id, &given).unwrap_err();
        assert!(error.contains("does not match"), "{error}");
        assert_eq!(fs::read_to_string(requirements_path(root)).unwrap(), before);
    }
}

#[test]
fn additions_reorder_a_renamed_heading_and_crlf_are_written() {
    let added = "## MODIFIED\n\n### REQUIREMENT REQ-auth-001\n\nThe system SHALL keep one session per user. The system SHALL log the actor. The system SHALL expire an idle session.\n\nAcceptance Criteria\n- One session per user.\n- The actor is logged.\n- An idle session expires.\n";
    let inserted = "## MODIFIED\n\n### REQUIREMENT REQ-auth-001\n\nThe system SHALL keep exactly one session per user. The system SHALL log the actor.\n\nAcceptance Criteria\n- One session per user.\n- The actor is logged.\n";
    let reordered = "## MODIFIED\n\n### REQUIREMENT REQ-auth-001\n\nThe system SHALL log the actor. The system SHALL keep one session per user.\n\nAcceptance Criteria\n- The actor is logged.\n- One session per user.\n";
    let crlf = KEPT_REQUIREMENTS.replace('\n', "\r\n");
    let same = "## MODIFIED\n\n### REQUIREMENT REQ-auth-001\n\nThe system SHALL keep one session per user. The system SHALL log the actor.\n\nAcceptance Criteria\n- One session per user.\n- The actor is logged.\n";
    for (requirements, delta, needle) in [
        (KEPT_REQUIREMENTS, added, "expire an idle session"),
        (KEPT_REQUIREMENTS, inserted, "exactly one session"),
        (KEPT_REQUIREMENTS, reordered, "### REQ-auth-001: Sessions"),
        (crlf.as_str(), same, "SHALL log the actor"),
    ] {
        let temp = TempDir::new().unwrap();
        let root = temp.path();
        let record = approved_loss(root, requirements, delta);
        materialize_change_deltas(root, &record.id).unwrap();
        let written = fs::read_to_string(requirements_path(root)).unwrap();
        assert!(written.contains(needle), "{written}");
    }
}

#[test]
fn removing_a_requirement_requires_the_definition_digest() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let delta = "## REMOVED\n\n### REQUIREMENT REQ-auth-001\n";
    let record = approved_loss(root, KEPT_REQUIREMENTS, delta);
    let before = fs::read_to_string(requirements_path(root)).unwrap();
    let error = materialize_change_deltas(root, &record.id).unwrap_err();
    assert!(error.contains("The system SHALL log the actor."), "{error}");
    assert!(error.contains("--allow-loss"), "{error}");
    assert_eq!(fs::read_to_string(requirements_path(root)).unwrap(), before);

    let digest = approval_digest(root, &record);
    materialize_change_deltas_allowing_loss(root, &record.id, &digest).unwrap();
    assert!(!fs::read_to_string(requirements_path(root)).unwrap().contains("### REQ-auth-001"));
}

#[test]
fn a_block_that_grew_after_approval_keeps_the_base_guard_refusal() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let record = change_approved_against_old_requirement(root);
    let merged = main_moved_requirements();
    fs::write(requirements_path(root), &merged).unwrap();
    let digest = approval_digest(root, &record);

    let error = materialize_change_deltas_allowing_loss(root, &record.id, &digest).unwrap_err();

    assert!(error.contains("canonical text that has changed since"), "{error}");
    assert!(!error.contains("--allow-loss"), "{error}");
    assert_eq!(fs::read_to_string(requirements_path(root)).unwrap(), merged);
}

#[test]
fn a_colon_heading_and_a_wrapped_bullet_still_count() {
    let requirements = "---\nspec: auth.spec.md\n---\n\n# Requirements\n\n### REQ-auth-001\n\nThe system SHALL keep one session per user.\n\nAcceptance Criteria:\n- A session expires after one day\n  and its token is revoked.\n";
    let delta = "## MODIFIED\n\n### REQUIREMENT REQ-auth-001\n\nThe system SHALL keep one session per user.\n\nAcceptance Criteria:\n- A session expires after one day.\n";
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let record = approved_loss(root, requirements, delta);
    let error = materialize_change_deltas(root, &record.id).unwrap_err();
    assert!(error.contains("and its token is revoked"), "{error}");
}

#[test]
fn a_dropped_shall_is_not_kept_by_words_from_another_sentence() {
    let requirements = "---\nspec: auth.spec.md\n---\n\n# Requirements\n\n### REQ-auth-001\n\nThe tool SHALL NOT write the file. Dry-run SHALL NOT write the file.\n\nAcceptance Criteria\n- The file stays unwritten.\n";
    let delta = "## MODIFIED\n\n### REQUIREMENT REQ-auth-001\n\nThe tool SHALL write the file. Dry-run SHALL NOT write the file.\n\nAcceptance Criteria\n- The file stays unwritten.\n";
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let record = approved_loss(root, requirements, delta);
    let error = materialize_change_deltas(root, &record.id).unwrap_err();
    assert!(error.contains("SHALL NOT write the file"), "{error}");
}

#[test]
fn a_short_word_before_a_period_does_not_hide_a_dropped_shall_not() {
    let requirements = "---\nspec: auth.spec.md\n---\n\n# Requirements\n\n### REQ-auth-001\n\nThe tool SHALL NOT write the file.\n\nAcceptance Criteria\n- The file stays unwritten.\n";
    let delta = "## MODIFIED\n\n### REQUIREMENT REQ-auth-001\n\nThe tool SHALL write to it. Dry-run SHALL NOT write the file.\n\nAcceptance Criteria\n- The file stays unwritten.\n";
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let record = approved_loss(root, requirements, delta);
    let error = materialize_change_deltas(root, &record.id).unwrap_err();
    assert!(error.contains("SHALL NOT write the file"), "{error}");
}

#[test]
fn a_backtick_or_a_lowercase_letter_does_not_hide_a_dropped_shall_not() {
    let requirements = "---\nspec: auth.spec.md\n---\n\n# Requirements\n\n### REQ-auth-001\n\nThe tool SHALL NOT write the file.\n\nAcceptance Criteria\n- The file stays unwritten.\n";
    for sentence in [
        "The tool SHALL write to it. `Dry-run` SHALL NOT write the file.",
        "The tool SHALL write to it. dry-run SHALL NOT write the file.",
    ] {
        let delta = format!("## MODIFIED\n\n### REQUIREMENT REQ-auth-001\n\n{sentence}\n\nAcceptance Criteria\n- The file stays unwritten.\n");
        let temp = TempDir::new().unwrap();
        let root = temp.path();
        let record = approved_loss(root, requirements, &delta);
        let error = materialize_change_deltas(root, &record.id).unwrap_err();
        assert!(error.contains("SHALL NOT write the file"), "{sentence}: {error}");
    }
}

#[test]
fn two_list_items_do_not_keep_one_shall_sentence() {
    let requirements = "---\nspec: auth.spec.md\n---\n\n# Requirements\n\n### REQ-auth-001\n\nThe system SHALL log every actor.\n\nAcceptance Criteria\n- The actor is logged.\n";
    let delta = "## MODIFIED\n\n### REQUIREMENT REQ-auth-001\n\n- The system\n- SHALL log every actor.\n\nAcceptance Criteria\n- The actor is logged.\n";
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let record = approved_loss(root, requirements, delta);
    let error = materialize_change_deltas(root, &record.id).unwrap_err();
    assert!(error.contains("SHALL log every actor"), "{error}");
}

#[test]
fn a_parenthesis_bullet_a_tab_bullet_and_a_closed_heading_are_kept() {
    let cases = [
        "1) The record is kept.",
        "-\tThe record is kept.",
    ];
    for bullet in cases {
        let requirements = format!("---\nspec: auth.spec.md\n---\n\n# Requirements\n\n### REQ-auth-001\n\nThe system SHALL keep the record.\n\nAcceptance Criteria\n{bullet}\n");
        let delta = "## MODIFIED\n\n### REQUIREMENT REQ-auth-001\n\nThe system SHALL keep the record.\n\nAcceptance Criteria\n- The record stays.\n";
        let temp = TempDir::new().unwrap();
        let root = temp.path();
        let record = approved_loss(root, &requirements, delta);
        let error = materialize_change_deltas(root, &record.id).unwrap_err();
        assert!(error.contains("The record is kept."), "{bullet}: {error}");
    }
    let requirements = "---\nspec: auth.spec.md\n---\n\n# Requirements\n\n### REQ-auth-001\n\nThe system SHALL keep the record.\n\n#### Acceptance Criteria ####\n- The record is kept.\n";
    let delta = "## MODIFIED\n\n### REQUIREMENT REQ-auth-001\n\nThe system SHALL keep the record.\n\nAcceptance Criteria\n- The record stays.\n";
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let record = approved_loss(root, requirements, delta);
    let error = materialize_change_deltas(root, &record.id).unwrap_err();
    assert!(error.contains("The record is kept."), "{error}");
}

#[test]
fn a_closing_quote_ends_the_sentence_so_the_note_may_go() {
    let requirements = "---\nspec: auth.spec.md\n---\n\n# Requirements\n\n### REQ-auth-001\n\n\u{201c}The system SHALL retain each audit record.\u{201d} A note follows.\n\nAcceptance Criteria\n- The record is retained.\n";
    let kept = "## MODIFIED\n\n### REQUIREMENT REQ-auth-001\n\n\u{201c}The system SHALL retain each audit record.\u{201d}\n\nAcceptance Criteria\n- The record is retained.\n";
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let record = approved_loss(root, requirements, kept);
    materialize_change_deltas(root, &record.id).unwrap();

    let dropped = "## MODIFIED\n\n### REQUIREMENT REQ-auth-001\n\nThe system SHALL keep a different promise. A note follows.\n\nAcceptance Criteria\n- The record is retained.\n";
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let record = approved_loss(root, requirements, dropped);
    let error = materialize_change_deltas(root, &record.id).unwrap_err();
    assert!(error.contains("SHALL retain each audit record"), "{error}");
}

#[test]
fn a_unicode_word_and_a_decimal_stay_inside_the_sentence() {
    let requirements = "---\nspec: auth.spec.md\n---\n\n# Requirements\n\n### REQ-auth-001\n\nThe system SHALL keep 2.0 sessions for 世界.\n\nAcceptance Criteria\n- 2.0 sessions remain.\n";
    let delta = "## MODIFIED\n\n### REQUIREMENT REQ-auth-001\n\nThe system SHALL keep 2.0 sessions.\n\nAcceptance Criteria\n- 2.0 sessions remain.\n";
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let record = approved_loss(root, requirements, delta);
    let error = materialize_change_deltas(root, &record.id).unwrap_err();
    assert!(error.contains("世界"), "{error}");
}


#[test]
fn dropping_an_item_under_a_shall_lead_in_is_refused() {
    let requirements = "---\nspec: auth.spec.md\n---\n\n# Requirements\n\n### REQ-auth-001\n\nThe tool SHALL refuse when:\n- the digest is stale\n- the file is missing\n\nAcceptance Criteria\n- The refusal names the file.\n";
    let delta = "## MODIFIED\n\n### REQUIREMENT REQ-auth-001\n\nThe tool SHALL refuse when:\n- the digest is stale\n\nAcceptance Criteria\n- The refusal names the file.\n";
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let record = approved_loss(root, requirements, delta);
    let error = materialize_change_deltas(root, &record.id).unwrap_err();
    assert!(error.contains("the file is missing"), "{error}");
}

/// The outcome of writing `after` over a requirement whose text is `before`.
fn written_over(before: &str, after: &str) -> Result<ChangeRecord, String> {
    let requirements = format!(
        "---\nspec: auth.spec.md\n---\n\n# Requirements\n\n### REQ-auth-001\n\n{before}\n\n#### Acceptance Criteria\n\n- The refusal names the file.\n"
    );
    let delta = format!(
        "## MODIFIED\n\n### REQUIREMENT REQ-auth-001\n\n{after}\n\n#### Acceptance Criteria\n\n- The refusal names the file.\n"
    );
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    let record = approved_loss(root, &requirements, &delta);
    materialize_change_deltas(root, &record.id)
}

#[test]
fn a_dropped_list_item_is_quoted_with_its_lead_in() {
    for (before, after) in [
        (
            "The tool SHALL refuse when:\n- the digest is stale\n- the file is missing",
            "The tool SHALL refuse when:\n- the digest is stale",
        ),
        (
            "A note. The tool SHALL refuse when:\n\n1. the digest is stale\n2. the file\n   is missing",
            "A note. The tool SHALL refuse when:\n\n1. the digest is stale",
        ),
        (
            "The tool SHALL refuse when\n\n* the digest is stale\n\n* the file is missing",
            "The tool SHALL refuse when\n\n* the digest is stale",
        ),
    ] {
        let error = written_over(before, after).unwrap_err();
        assert!(
            error.contains("The tool SHALL refuse when the file is missing")
                || error.contains("The tool SHALL refuse when: the file is missing"),
            "{error}"
        );
        assert!(!error.contains("when:."), "{error}");
        assert!(!error.contains("digest is stale"), "{error}");
    }
}

#[test]
fn a_dropped_nested_list_item_is_refused() {
    let before = "The tool SHALL refuse when:\n- the file is:\n  - missing\n  - a link\n- the digest is stale";
    let error = written_over(before, &before.replace("\n  - a link", "")).unwrap_err();
    assert!(
        error.contains("The tool SHALL refuse when: the file is: a link"),
        "{error}"
    );
    assert!(!error.contains("missing"), "{error}");

    let before = "- The tool SHALL accept:\n\t- a digest\n\t- a prefix";
    let error = written_over(before, &before.replace("\n\t- a prefix", "")).unwrap_err();
    assert!(
        error.contains("The tool SHALL accept: a prefix"),
        "{error}"
    );
}

#[test]
fn list_items_reordered_added_or_moved_into_prose_are_written() {
    let before = "The tool SHALL refuse when:\n- the digest is stale\n- the file is missing";
    for after in [
        "The tool SHALL refuse when:\n- the file is missing\n- the digest is stale",
        "The tool SHALL refuse when:\n- the digest is stale\n- the disk is full\n- the file is missing",
        "The tool SHALL refuse when the digest is stale or the file is missing.",
        "The tool SHALL refuse when:\n\n* the digest is stale\n* the file\n  is missing",
    ] {
        written_over(before, after).unwrap_or_else(|error| panic!("{after}\n{error}"));
    }
}

#[test]
fn an_item_with_its_own_shall_does_not_borrow_the_lead_in() {
    for after in [
        "The tool SHALL handle:\n- Dry-run SHALL NOT write the file.",
        "The tool SHALL write to:\n- the log\n- `Dry-run` SHALL NOT write the file",
    ] {
        let error = written_over("The tool SHALL NOT write the file.", after).unwrap_err();
        assert!(error.contains("The tool SHALL NOT write the file."), "{error}");
    }
}

#[test]
fn a_lead_in_reaches_only_its_own_list() {
    // The acceptance bullets and a later list do not belong to the first sentence, so rewording
    // that sentence loses that sentence alone.
    let error = written_over(
        "The tool SHALL log every actor\n\n- by name\n\nOther notes:\n\n- a note",
        "The tool SHALL log each actor\n\n- by name\n\nOther notes:\n\n- a note",
    )
    .unwrap_err();
    assert!(error.contains("SHALL log every actor by name"), "{error}");
    assert!(!error.contains("actor a note"), "{error}");
    assert!(!error.contains("names the file"), "{error}");
}
