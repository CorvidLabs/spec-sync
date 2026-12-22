---
change: speed-up-strict-check-run-scoped-memos-warm-thread-git-coverage-overlap-t4-validation-record-pools-ring-sha-256-and-one
artifact: tasks
---

# Tasks

- [x] Run-scoped confined-read memo (content, clone outside the lock)
- [x] Record phase reads through the memo (TOCTOU-safe: validation-time bytes)
- [x] File-hash memo, stat memo (high repeat counts only), directory-listing memo, frontmatter parse memo
- [x] Prune fast path from run-observed entries
- [x] Dedicated T4 pools for validation and recording
- [x] Warm threads: unmerged paths, lost-req guard+facts, history fragments, coverage
- [x] Native work-tree fast path (forced case only; spawn fallback preserved)
- [x] ring SHA-256 via aarch64 crypto extensions (digest-identical)
- [x] Scaffold-marker one-read-per-file restructure (marker-major warning order preserved)
- [x] Process-cached canonical root + Dir handles; cached heading/type-level regexes
- [x] Spec tables updated for new exports (`specsync check --fix`); fmt + clippy hygiene
