# Lesson bundle: ship-status-names-the-open-change-that-ship-archives-first

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Ship-status names the open change that ship archives first
- **Kind**: BugFix
- **Specs**: cmd_change
- **Paths**: src/commands/change.rs, tests/integration/ship_status_archive_order.rs, tests/integration.rs, CHANGELOG.md, specs/cmd_change/cmd_change.3md, specs/cmd_change/testing.md
- **Acceptance**: With two open changes, ship-status on the one ship refuses exits 1 and names the earlier change with the same sentence ship prints, and its Next line points at that earlier change.
- **Acceptance**: That blocker is reported before a review is recorded for the change that cannot ship yet.
- **Acceptance**: The change that has to be archived first does not get that sentence as a blocker.

## Evidence

- Verification commit: `94c12b7608cf0746eea4ff7e9d689092ec1e6c75`
- Base commit: `778a111a7caccd31e0f9fb52f61601828d84f006`
- Verified by: `specsync check --spec cmd_change`

## From the change's context.md

# Context

Issue #1164. With several changes open, `change ship` archives them in a fixed order (by state, then by change id) and refuses any other change with the sentence from `pull_request_archive_sentence`. `change ship-status` did not know that order. It could report a later change as ready and name `change ship <later>` as the next step, and `ship` then refused it. Before the review it only warned that other active changes remain, without saying which change has to go first.

The cost is a review. `change review` binds the workspace, so a review recorded for a change that cannot ship yet goes stale as soon as the earlier changes are archived.

Authority for this fix is Leif's 2026-12-09 request to fix #1164. The expected behavior is the one he wrote on the issue. No approval is recorded in his name. Existing criteria SHIP-4.a, SHIP-9.a, and SHIP-10 already say the readiness answer names the one thing holding the change, and that more than one open change is told which one to archive first.

The order already lives in `ordered_archive_id` and `pull_request_archive_sentence` in `src/commands/change.rs`. Ship-status has to use those, not a second ordering.

## From the change's design.md

# Design

`change ship` already refuses a change that is not `ordered_archive_id` by returning `pull_request_archive_sentence` before it looks at readiness. `change ship-status` asks that same pair.

When the change is still open and is not the one that has to be archived first, the report gains that sentence as a blocker. `ready_to_finalize` stays false because the blocker list is not empty, so the command exits 1. `ship_next`, which the text `Next:` line prints, is `run` plus the command inside the sentence (`specsync change ship <earlier>` when that change can ship, otherwise `specsync change status <earlier>`).

This is computed before a review exists, so the next step is the earlier change rather than `change review` or `change ship` of the one that cannot ship yet. The review stage does not tell the operator to record that review while the hold applies.

An archived or retired change does not gain the blocker: `change ship` on an archived change does not refuse with that sentence. The change that sorts first does not gain it either. A sequence-ledger freeze, an upstream archive, an ownership hold, or a ledger refusal that already names its own way out still leads the next step, as those reports already require. Archive order leads before check, review, or ship of this change.

The sibling warning about finalizing one at a time stays. It does not name the change that has to go first; the blocker does.

## From the change's testing.md

# Testing

`ship_status_names_the_change_ship_would_archive_first` in `tests/integration/ship_status_archive_order.rs` opens two documentation changes. It checks the later one last, so that change's verification is current. Before its review, and again after the review that would otherwise make it ready to finalize, `change ship-status` must exit 1, list the sentence `change ship <later> --dry-run` prints, and point `Next:` at the earlier change. The earlier change's own ship-status must not list that sentence.

On the unfixed binary the later change's ship-status exits 0. After the review it also says ready to finalize and names `change ship <later>`.

Run `cargo test --test integration ship_status_names_the_change_ship_would_archive_first`.

Re-run on this tree after the implementing turn stopped: 1 passed, 0 failed, 829 filtered out, exit 0, 29.92s. The other 829 integration tests were not run.

## Where these lessons go

- `specs/cmd_change/cmd_change.3md`
