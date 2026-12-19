---
change: fix-1181-materialize-trailing-blank
artifact: plan
---

# Plan

## Approach

In `apply_markdown_block`'s append branch (the `else` at the end of the
function), after composing `output`, trim the appended tail so the result ends
with exactly one `line_ending`. Only the appended tail is touched: the
existing content's own bytes (including any pre-existing multiple trailing
newlines the file already had) stay as they are. Then add a red/green
change-test that materializes an ADDED requirement at EOF and asserts the file
ends with exactly one `\n` (plus a `\r\n` variant), asserting
`git diff --check`-style emptiness is covered by the exact-bytes assertion.

## Out of scope

- No change to block matching, MODIFIED/REMOVED paths, or the in-place splice.
- No journal or `write_prepared_files` changes.
- No re-trimming of pre-existing trailing whitespace on unrelated edits.

## Risks

Low: one output-formatting branch. Existing tests that byte-compare appended
output may assert the old double newline; those tests will name themselves and
get updated only if their intent is the surrounding content, not the bug.

## Constraints consulted

none

## Steps

1. Write the failing test (EOF append leaves exactly one newline; `\r\n`
   variant included).
2. Fix the append branch in `apply_markdown_block`.
3. Run the focused test, then the full test suite and lint.
