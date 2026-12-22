---
kind: evidence
id: 2026-12-19-review-staleness-red-green
aliases: []
claim: "Red-first for REQ-cmd-change-050: tests/cmd_change.rs a_review_survives_a_sessions_only_commit_and_a_product_file_commit_still_stales_it (new target), the flipped listed_prefix_commit_after_review_keeps_review_current (unit and _through_the_cli), and status_and_check_text_render_the_list_only_when_non_empty all failed on unfixed code and pass after the fix, via cargo test --locked on 2026-12-19. Full cargo test --locked suite: running with GIT_CONFIG_GLOBAL=/dev/null because this Mac's global gitconfig tag.gpgsign=true makes the changelog fixture's plain git tag v0.1 open vi and deadlock a no-tty suite; pre-existing and unrelated to this change."
result: passed
evidence_kind: product-test
case: [TC-cmd_change-review-staleness-ignores-session-records]
case_digest: [1aec4133c1edf35524490db86c38a88ad39e7b2b93e0eacd65702fced665aaa4]
revision: 2213aaf34ea26320a9e985747d870fcc6d297864
content: c6d745703f0c51c8c8fe33f154265d80d8fd9e4aa0458d81a9647d0a2ecef11b
environment: local-macos-arm64
criteria: [SHIP-3.a]
requirements: [REQ-cmd-change-050]
contracts: []
limitations: []
observed: 2026-12-20T00:02:30Z
actor:
  - terminal: t28h
---
**Red-first for REQ-cmd-change-050: tests/cmd_change.rs a_review_survives_a_sessions_only_commit_and_a_product_file_commit_still_stales_it (new target), the flipped listed_prefix_commit_after_review_keeps_review_current (unit and _through_the_cli), and status_and_check_text_render_the_list_only_when_non_empty all failed on unfixed code and pass after the fix, via cargo test --locked on 2026-12-19. Full cargo test --locked suite: running with GIT_CONFIG_GLOBAL=/dev/null because this Mac's global gitconfig tag.gpgsign=true makes the changelog fixture's plain git tag v0.1 open vi and deadlock a no-tty suite; pre-existing and unrelated to this change.**

Recorded as passed in local-macos-arm64 at revision 2213aaf34ea2, observed 2026-12-20T00:02:30Z.
