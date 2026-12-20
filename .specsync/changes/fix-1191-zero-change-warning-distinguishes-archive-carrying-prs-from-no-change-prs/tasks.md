---
change: fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs
artifact: tasks
---

# Tasks

- [ ] Read .github/scripts/archive-readiness.sh (zero-workspace branch) and pull_request_archive_sentence in src/commands/change.rs.
- [ ] Add archive-addition detection (PR diff under .specsync/archive/) and the carried-archive sentence in BOTH places, word-for-word.
- [ ] Red-first tests: shell test in .github/scripts/test-archive-readiness.sh; Rust test in tests/cmd_change.rs; integration pin in tests/integration/documented_workflows.rs if it pins the sentence.
- [ ] Green lane: cargo test --locked, shell test, fmt, clippy; chough cases check; change check --commit; ready exit 0.
