// Issue #1181: materializing an `## ADDED` requirement at the end of a module's
// requirements.md must leave exactly one trailing newline. The append branch of
// `apply_markdown_block` re-emits the block with a trailing blank line
// (`{line_ending}{line_ending}` after the content) so a block spliced mid-file keeps
// one blank line after it — but at EOF that blank line is a "new blank line at EOF"
// for `git diff --check`, which fails the shipped range.

mod materialize_trailing_newline {
    use super::*;

    /// A living requirements.md whose last block is REQ-auth-001: an ADDED REQ-auth-002 has
    /// nowhere to splice and is appended at EOF.
    const EOF_REQUIREMENTS: &str = "---\nspec: auth.spec.md\n---\n\n# Requirements\n\n### REQ-auth-001\n\nThe system SHALL keep one session per user.\n";

    const ADDED_AT_EOF: &str = "## ADDED\n\n### REQUIREMENT REQ-auth-002\n\nThe system SHALL log every sign-in.\n\nAcceptance Criteria\n- Every sign-in is logged.\n";

    const ADDED_CONTENT: &str = "The system SHALL log every sign-in.\n\nAcceptance Criteria\n- Every sign-in is logged.";

    fn eof_requirements_path(root: &Path) -> PathBuf {
        root.join("specs/auth/requirements.md")
    }

    /// Length of the run of line-ending bytes (`\r` and `\n`) at the end of `text`.
    fn trailing_newline_run(text: &str) -> usize {
        text.len() - text.trim_end_matches(['\r', '\n']).len()
    }

    /// The last `count` bytes of `bytes` as a lossy string, for assertion messages.
    fn tail(bytes: &[u8], count: usize) -> String {
        String::from_utf8_lossy(&bytes[bytes.len().saturating_sub(count)..]).into_owned()
    }

    /// The append branch directly: a source with no matching block gets the requirement
    /// appended, and the result ends with exactly one `\n` — not the replacement's own
    /// trailing blank line.
    #[test]
    fn an_added_requirement_appended_at_eof_leaves_exactly_one_trailing_newline() {
        let appended = apply_markdown_block(
            EOF_REQUIREMENTS,
            "### ",
            "REQ-auth-002",
            ADDED_CONTENT,
            DeltaOperation::Added,
        )
        .unwrap();
        assert!(
            appended.ends_with("- Every sign-in is logged.\n"),
            "the appended file must end with exactly one newline, tail: {:?}",
            tail(appended.as_bytes(), 8)
        );
        assert_eq!(
            trailing_newline_run(&appended),
            1,
            "exactly one trailing newline byte, not the replacement's blank line: {:?}",
            tail(appended.as_bytes(), 8)
        );
        // The separator blank line between the pre-existing content and the new block stays.
        assert!(
            appended.contains("one session per user.\n\n### REQ-auth-002\n"),
            "the appended block keeps its separator blank line: {appended}"
        );
    }

    /// CRLF variant: a source with `\r\n` endings appends with `\r\n`, and the result ends
    /// with exactly one `\r\n` — one CRLF pair, not two.
    #[test]
    fn an_added_requirement_appended_at_eof_with_crlf_endings_leaves_exactly_one_trailing_crlf()
    {
        let source = EOF_REQUIREMENTS.replace('\n', "\r\n");
        let appended = apply_markdown_block(
            &source,
            "### ",
            "REQ-auth-002",
            "The system SHALL log every sign-in.\r\n\r\nAcceptance Criteria\r\n- Every sign-in is logged.",
            DeltaOperation::Added,
        )
        .unwrap();
        assert!(
            appended.ends_with("- Every sign-in is logged.\r\n"),
            "the appended file must end with exactly one CRLF, tail: {:?}",
            tail(appended.as_bytes(), 10)
        );
        assert_eq!(
            trailing_newline_run(&appended),
            2,
            "exactly one CRLF pair (two bytes), not the replacement's blank line: {:?}",
            tail(appended.as_bytes(), 10)
        );
    }

    /// REQ-change-eof-newline-002: an in-place modification never re-trims the file's own
    /// tail bytes. A file that already ends with two newlines still ends with two after a
    /// block earlier in the file is modified: only an appended tail is normalized.
    #[test]
    fn an_in_place_modification_keeps_the_files_own_trailing_newlines() {
        let source = format!("{EOF_REQUIREMENTS}\n### REQ-auth-002\n\nThe system SHALL log every sign-in.\n\n");
        assert_eq!(
            trailing_newline_run(&source),
            2,
            "the fixture must already end with two newlines"
        );
        let modified = apply_markdown_block(
            &source,
            "### ",
            "REQ-auth-001",
            "The system SHALL keep one session per user and log sign-ins.",
            DeltaOperation::Modified,
        )
        .unwrap();
        assert!(
            modified.ends_with("The system SHALL log every sign-in.\n\n"),
            "the file's own tail bytes survive an in-place edit: {:?}",
            tail(modified.as_bytes(), 10)
        );
        assert_eq!(trailing_newline_run(&modified), 2);
    }

    /// The real path end to end: an approved change whose ADDED requirement materializes at
    /// the end of requirements.md writes a file ending with exactly one trailing newline.
    #[test]
    fn materializing_an_added_requirement_at_eof_writes_exactly_one_trailing_newline() {
        let temp = TempDir::new().unwrap();
        let root = temp.path();
        let record = completed_section_only_current_record(root, ADDED_AT_EOF);
        fs::write(eof_requirements_path(root), EOF_REQUIREMENTS).unwrap();
        let record =
            approve_definition(root, &record.id, Some("Scope owner".into()), None).unwrap();
        materialize_change_deltas(root, &record.id).unwrap();
        let written = fs::read(eof_requirements_path(root)).unwrap();
        eprintln!(
            "materialized requirements.md tail bytes: {:?}",
            tail(&written, 8)
        );
        assert!(
            written.ends_with(b"- Every sign-in is logged.\n"),
            "the materialized file must end with exactly one newline, tail: {:?}",
            tail(&written, 8)
        );
        assert_eq!(
            trailing_newline_run(&String::from_utf8_lossy(&written)),
            1,
            "exactly one trailing newline byte, not a blank line at EOF: {:?}",
            tail(&written, 8)
        );
    }
}
