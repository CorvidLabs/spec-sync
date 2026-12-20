---
id: fix-1197-review-walk-utf8-decode-order
state: verifying
type: bug_fix
base_commit: b5cd598a350c54a3d97f49b855104aa130191bb8
---

# Fix-1197-review-walk-utf8-decode-order

## Intent

fix-1197-review-walk-utf8-decode-order

## Affected Canonical Specs

- `cmd_change`
- `change`

## Acceptance Criteria

- After a scoped review is recorded, a descendant commit that touches only non-UTF-8-named files under a configured verification_ignored_paths prefix keeps the review current and change ship/finalize can proceed; a non-UTF-8 path outside the ignore-set still fails the walk with the existing error; every decodable path keeps its previous behavior

## No-spec Rationale

The fix preserves the approved contract of REQ-cmd-change-050 and REQ-change-114: the walk still reads the one validated ignore-set and still proves that nothing beyond the change's own lifecycle records and ignored prefixes changed in a review descendant. It only moves the ignore filter before the UTF-8 decode of Git's raw path bytes, so a descendant touching only a non-UTF-8-named file under an ignored prefix no longer makes the walk Unavailable. No canonical requirement or Public API text changes.
