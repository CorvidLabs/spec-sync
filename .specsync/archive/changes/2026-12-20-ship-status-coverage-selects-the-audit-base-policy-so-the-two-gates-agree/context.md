---
change: ship-status-coverage-selects-the-audit-base-policy-so-the-two-gates-agree
artifact: context
---

# Context

Three unresolved codex P2 review threads on PR #1199 (`src/change/validate_loaded_change.rs`) name one root inconsistency: `meaningful_paths_coverage_blocker` — the shared meaningful-paths coverage comparison that `change ship-status` runs (REQ-cmd-change-049) — reads only the CURRENT SDD policy (`.specsync/sdd.json` in the working tree), while `change audit --strict` selects the BASE policy: the policy at the comparison base when the delivery disables SDD or turns off `require_change_for_meaningful_files` after the base required coverage (`check_project_with_command_output` in `src/change/historical_definition_digest_matches.rs`, via `policy_at_comparison_base`).

So a delivery that flips the policy can report `ready_to_finalize: true` from ship-status while `change audit --strict` rejects the same delivery with audit's uncovered-meaningful-paths sentence. Confirmed pre-fix with the built binary against a temporary git project: with the delivery committing `enabled: false` (or `require_change_for_meaningful_files: false`) plus an uncovered `docs/NOTES.md`, audit exits 1 naming the uncovered paths while ship-status exits 0 with `ready_to_finalize: true`.

Constraints already in the codebase:

- REQ-cmd-change-049: ship-status must run the very comparison audit runs, through the one shared implementation, so readiness and audit can never disagree about coverage.
- The #1149 rule (Codex): a branch does not leave the comparison by disabling or deleting its own policy — `policy_at_comparison_base` and `sdd_enabled_here_or_at_comparison_base` already encode it for `check --strict` and audit.
- The fix must reuse audit's base-policy logic, not duplicate it: the policy selection moves into one shared helper that both gates call.
- The ship-status blocker sentence and its wording pins stay byte-identical; only the policy selection changes.
- The change workspace is `--no-spec-change`: only private helpers and one shared function change; no public API export changes, so no spec text changes.

Ruled out: teaching only `meaningful_paths_coverage_blocker` to read the base policy inline — that would duplicate audit's selection a second time, the exact drift class the threads report.
