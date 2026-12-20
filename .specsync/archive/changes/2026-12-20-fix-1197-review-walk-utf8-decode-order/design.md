---
change: fix-1197-review-walk-utf8-decode-order
artifact: design
---

# Design

- One decode-order change in `review_commit_walk`
  (src/change/historical_definition_digest_matches.rs): the ignore filter
  runs on the raw `diff-tree -z` path bytes before the UTF-8 decode, using
  the existing `git_path_bytes_are_verification_ignored` helper — the same
  byte-prefix semantics `path_is_verification_ignored` has, and the same
  helper the verification inventory walk already uses.
- The walk still reads the one validated ignore-set through
  `validated_verification_ignored_paths`; no second copy is introduced.
- The non-UTF-8 decode error stays for paths that are not ignored, so a
  descendant with a non-UTF-8 name outside the ignore-set still makes the
  walk Unavailable exactly as before.
- No public API, requirement text or spec changes: `--no-spec-change`,
  with the rationale recorded in `change.md`.
