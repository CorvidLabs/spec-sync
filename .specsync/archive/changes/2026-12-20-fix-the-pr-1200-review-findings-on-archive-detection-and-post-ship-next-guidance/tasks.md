---
change: fix-the-pr-1200-review-findings-on-archive-detection-and-post-ship-next-guidance
artifact: tasks
---

# Tasks

- [x] Write the focused tests first and confirm each fails for the reason the review names: nested-root shell case, `trunk` + `GITHUB_BASE_REF` shell case (plus the unset-env control), nested-root Rust parity case, `trunk` Rust case, end-to-end `change ship --json` next-guidance case, matcher unit test. (The shell nested-root case failed with the zero-change sentence pre-fix; the trunk Rust case and the ship next-guidance case failed pre-fix — the ship case was re-verified by temporarily reverting the two call sites, which produced `next` = the carried sentence; the nested-root Rust case passes pre-fix by design: it pins the Rust side's already-correct parity.)
- [x] Fix the shell gate: `pull_request_adds_archives` drops the doubled `--show-prefix` pathspec (plain `.specsync/archive/`, cwd-relative like the Rust producer) and resolves the diff ref through a `pull_request_diff_reference` fallback that honors `GITHUB_BASE_REF` only when `origin/<base>` resolves; `archived_upstream`'s #902 test is untouched.
- [x] Fix the Rust gate: `pull_request_adds_archive_files` resolves its diff ref through the same `pull_request_diff_reference` fallback; the two gate sentences stay byte-identical.
- [x] Fix the blocking finding: `is_no_open_workspace_sentence` matches either gate sentence; `run_prepare_pr` and the `run_ship` finalize path use it at both call sites so `pull_request_ready_next()` / `ship_next_action()` still fire on the archive tip.
- [x] Run the full verification lane (pinned toolchain): `cargo test --locked --all-targets` (4224 passed, 0 failed, 2 ignored), `bash .github/scripts/test-archive-readiness.sh` (ok), `cargo fmt --all -- --check` (clean), `cargo clippy --all-targets -- -D warnings` (clean) — all green. The first full-suite run failed two slow git-heavy `change_tests` under parallel load; both passed in isolation and on the full rerun.
- [x] Commit locally on this branch with an honest message; stop at the approval gate and record nothing (no approval, no gate, no decision).
