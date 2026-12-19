---
change: fix-1184-zero-changes
artifact: docs
---

# Docs

No user-facing documentation pins the old sentence: the README, `site/` and `docs/` do not quote it, so there is nothing to rewrite there. The two docs of this sentence are the ones that keep it in step, and both are updated with the fix: the header comment of `.github/scripts/archive-readiness.sh`, which states the in-step promise and now names #1184, and the doc comment with the `NO_CHANGE_WORKSPACE_SENTENCE` constant on `pull_request_archive_sentence` in `src/commands/change.rs`.
