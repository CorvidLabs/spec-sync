---
change: fix-1181-materialize-trailing-blank
artifact: requirements
---

# Requirements

## ADDED REQ-change-eof-newline-001

After materializing a delta that appends a block at the end of a canonical
file (e.g. an `## ADDED` requirement at EOF of `requirements.md`), the file
ends with exactly one trailing newline: `git diff --check` on the change's
range reports no `new blank line at EOF`.

## ADDED REQ-change-eof-newline-002

The trailing-newline rule holds for both line endings: an `\n` file stays
`\n`-terminated once, and a `\r\n` file stays `\r\n`-terminated once. Existing
files that already end with more than one newline are not silently re-trimmed
on unrelated materializations (only the appended tail is normalized).
