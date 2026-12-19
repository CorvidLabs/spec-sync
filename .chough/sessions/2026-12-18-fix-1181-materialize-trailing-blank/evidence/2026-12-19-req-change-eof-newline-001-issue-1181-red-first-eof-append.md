---
kind: evidence
id: 2026-12-19-req-change-eof-newline-001-issue-1181-red-first-eof-append
aliases: []
claim: "REQ-change-eof-newline-001 (issue #1181): red first, EOF append left two newlines (tail 67 65 64 2e 0a 0a); fix in apply_markdown_block append branch trims the appended tail to exactly one line ending. Green: an_added_requirement_appended_at_eof_leaves_exactly_one_trailing_newline and materializing_an_added_requirement_at_eof_writes_exactly_one_trailing_newline (end-to-end via materialize_change_deltas, written tail 6c 6f 67 67 65 64 2e 0a) pass, focused exit 0; git diff --check on specs/change/requirements.md exit 0; evidence table in the change's testing.md. Full cargo test: unit 3377 passed / 1 failed (flaky util::tests::test_read_memo_published_slots_keep_serving_after_budget, passes in isolation, unrelated module) / 2 ignored / 1 filtered (environmental fsmonitor hang), integration 830 passed / 0 failed; cargo clippy --all-targets -D warnings exit 0; cargo fmt --check exit 0. --requirement omitted: chough derives module 'change-eof-newline' from the id and cannot resolve it against the change module's delta."
result: passed
evidence_kind: product-test
revision: 19c239a31bbcb70847063a9706540732fa8c1711
content: 0080af65eb11504944f2ca22cdf742444fc00ce3035db13eb9011c55a78ebcb4
environment: local macOS, rust 1.89.0, branch fix/1181-materialize-trailing-blank, debug build of this tree
artifacts: [src/change_tests/materialize_trailing_newline.rs]
artifact_fingerprints:
  - path: src/change_tests/materialize_trailing_newline.rs
    digest: 69fbde5ad264ebb064bc62497bca1fee6891c74b99a91ca4b7e910a2b402e3ec
criteria: [SHIP-1]
requirements: []
contracts: []
limitations: []
observed: 2026-12-19T00:58:13Z
actor:
  - terminal: t25w
---
**REQ-change-eof-newline-001 (issue #1181): red first, EOF append left two newlines (tail 67 65 64 2e 0a 0a); fix in apply_markdown_block append branch trims the appended tail to exactly one line ending. Green: an_added_requirement_appended_at_eof_leaves_exactly_one_trailing_newline and materializing_an_added_requirement_at_eof_writes_exactly_one_trailing_newline (end-to-end via materialize_change_deltas, written tail 6c 6f 67 67 65 64 2e 0a) pass, focused exit 0; git diff --check on specs/change/requirements.md exit 0; evidence table in the change's testing.md. Full cargo test: unit 3377 passed / 1 failed (flaky util::tests::test_read_memo_published_slots_keep_serving_after_budget, passes in isolation, unrelated module) / 2 ignored / 1 filtered (environmental fsmonitor hang), integration 830 passed / 0 failed; cargo clippy --all-targets -D warnings exit 0; cargo fmt --check exit 0. --requirement omitted: chough derives module 'change-eof-newline' from the id and cannot resolve it against the change module's delta.**

Recorded as passed in local macOS, rust 1.89.0, branch fix/1181-materialize-trailing-blank, debug build of this tree at revision 19c239a31bbc, observed 2026-12-19T00:58:13Z.
