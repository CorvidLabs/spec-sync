---
change: fix-1181-materialize-trailing-blank
artifact: tasks
---

# Tasks

- [x] 1. Failing test: EOF append leaves exactly one trailing newline (and a `\r\n` variant).
- [x] 2. Fix the append branch of `apply_markdown_block` in `src/change/collect_requirement_ids.rs`.
- [x] 3. Full `cargo test` + lint green.
