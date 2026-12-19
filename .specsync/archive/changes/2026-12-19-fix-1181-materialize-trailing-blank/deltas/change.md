# Delta — change

## ADDED

### REQUIREMENT REQ-change-eof-newline-001

Materializing a delta that appends a block at the end of a canonical file
(e.g. an `## ADDED` requirement at EOF of `requirements.md`) SHALL leave the
file ending with exactly one trailing newline, so `git diff --check` on the
change's range reports no `new blank line at EOF`.

##### Acceptance Criteria

- Given a module whose `requirements.md` ends with exactly one newline, when
  an approved delta materializes an `## ADDED` requirement at the end, then
  the file ends with exactly one newline (was: two).
- Given the same materialization on a file using `
` endings, then the file
  ends with exactly one `
`.
- Given `git diff --check <base>` after `specsync change check <id> --commit`,
  then no `new blank line at EOF` is reported for the canonical file.

### REQUIREMENT REQ-change-eof-newline-002

The one-trailing-newline rule SHALL hold for both line endings: an `\n` file
stays `\n`-terminated once, and a `\r\n` file stays `\r\n`-terminated once.
Materialization SHALL NOT silently re-trim a file that already ends with more
than one newline on an unrelated in-place edit; only the appended tail is
normalized.

##### Acceptance Criteria

- Given a materialization that modifies an existing block in a file that
  already ends with two newlines, then the file still ends with two newlines
  (no silent trim of pre-existing tail bytes).
- Given an in-place `
` materialization, then the file's own bytes outside
  the replaced block are unchanged.
