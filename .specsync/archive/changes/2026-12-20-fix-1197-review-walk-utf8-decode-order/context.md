---
change: fix-1197-review-walk-utf8-decode-order
artifact: context
---

# Context

## What led here

Codex's P2 review on PR #1197 (thread PRRT_kwDORqhp_87GnhIf, file
src/change/historical_definition_digest_matches.rs): the scoped-review
descendant walk decoded each raw path from `git diff-tree -z` to UTF-8
before testing it against the validated `verification_ignored_paths`
prefixes. A descendant commit that touched only a non-UTF-8-named file
under a configured ignored prefix failed the walk with "a review
descendant contains a non-UTF-8 path, so the walk could not continue", so
review currency read Unavailable and `change ship`/`finalize` were blocked
even though the commit touched only ignored paths.

## What a session picking this up mid-flight needs to know

- The fix is one decode-order change in `review_commit_walk`: filter the
  raw bytes against the ignore prefixes first, via the existing
  `git_path_bytes_are_verification_ignored` helper (the verification
  inventory walk already uses it), then decode UTF-8 only for non-ignored
  paths. Validated entries are UTF-8, so for every decodable path the
  byte-prefix test and the string-prefix test agree; the non-UTF-8 error
  stays for non-ignored paths.
- This Mac's filesystem refuses non-UTF-8 name bytes at `fs::write`
  (errno 92, verified 2026-12-20), so the test plants the odd names
  through Git plumbing (`update-index --cacheinfo` + `commit-tree`); the
  walk reads the same raw bytes `git diff-tree -z` names, on every
  platform, with no skip.
- Contract surface: REQ-cmd-change-050 (the walk reads the one validated
  ignore-set) and REQ-change-114 (the list keeps another tool's record
  directory out). Neither requirement text changes — this is a
  `--no-spec-change` bug fix.
- The review thread stays unresolved until a human resolves it; this
  change stops at the approval gate and records no approval.
