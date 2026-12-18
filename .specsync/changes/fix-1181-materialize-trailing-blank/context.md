---
change: fix-1181-materialize-trailing-blank
artifact: context
---

# Context

## What led here

Issue #1181: materializing an `## ADDED` requirement at the end of a module's
`requirements.md` leaves the file ending in `\n\n`. A whitespace check such as
`git diff --check` then reports "new blank line at EOF", so every change that
appends a requirement needs a hand-trimmed follow-up commit after
`change check --commit`. That extra commit moves the tree after verification.

## What a session picking this up mid-flight needs to know

- The append path is the `else` branch of `apply_markdown_block` in
  `src/change/collect_requirement_ids.rs` (~line 3112): it appends the block,
  and the replacement itself ends with `{line_ending}{line_ending}`, so the
  written file ends with two newlines.
- The in-place (existing-block) path is NOT affected: it splices the
  replacement between surrounding bytes and preserves whatever followed.
- The write goes through `write_prepared_files` / `publish_prepared_files`;
  trimming belongs at the materializer level, not the journal layer.
- The repo's own `specs/change/requirements.md` and CI whitespace checks are
  the real-world consumer of this contract.
- Constraint from the issue: no behavior change beyond the trailing newline —
  do not touch block matching, the registry, or the journal.
