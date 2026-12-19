---
kind: evidence
id: 2026-12-19-req-change-eof-newline-002-issue-1181-the-one-trailing-newline
aliases: []
claim: "REQ-change-eof-newline-002 (issue #1181): the one-trailing-newline rule holds for both line endings and materialization never re-trims pre-existing tail bytes. Green: an_added_requirement_appended_at_eof_with_crlf_endings_leaves_exactly_one_trailing_crlf (CRLF source, tail 6c 6f 67 67 65 64 2e 0d 0a, newline run 2 bytes = one CRLF pair) and an_in_place_modification_keeps_the_files_own_trailing_newlines (a file already ending 0a 0a still ends 0a 0a after an in-place block modification); the in-place splice branch is untouched by the fix. Red first: the CRLF append failed pre-fix with tail 67 65 64 2e 0d 0a 0d 0a. Same suite and lint runs as REQ-change-eof-newline-001 (unit 3377/1 flaky/2 ignored/1 filtered, integration 830/0, clippy 0, fmt 0); evidence table in the change's testing.md. --requirement omitted: chough derives module 'change-eof-newline' from the id and cannot resolve it against the change module's delta."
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
observed: 2026-12-19T00:58:25Z
actor:
  - terminal: t25w
---
**REQ-change-eof-newline-002 (issue #1181): the one-trailing-newline rule holds for both line endings and materialization never re-trims pre-existing tail bytes. Green: an_added_requirement_appended_at_eof_with_crlf_endings_leaves_exactly_one_trailing_crlf (CRLF source, tail 6c 6f 67 67 65 64 2e 0d 0a, newline run 2 bytes = one CRLF pair) and an_in_place_modification_keeps_the_files_own_trailing_newlines (a file already ending 0a 0a still ends 0a 0a after an in-place block modification); the in-place splice branch is untouched by the fix. Red first: the CRLF append failed pre-fix with tail 67 65 64 2e 0d 0a 0d 0a. Same suite and lint runs as REQ-change-eof-newline-001 (unit 3377/1 flaky/2 ignored/1 filtered, integration 830/0, clippy 0, fmt 0); evidence table in the change's testing.md. --requirement omitted: chough derives module 'change-eof-newline' from the id and cannot resolve it against the change module's delta.**

Recorded as passed in local macOS, rust 1.89.0, branch fix/1181-materialize-trailing-blank, debug build of this tree at revision 19c239a31bbc, observed 2026-12-19T00:58:25Z.
