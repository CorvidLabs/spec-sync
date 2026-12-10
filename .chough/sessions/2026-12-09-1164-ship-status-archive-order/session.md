---
kind: session
id: 2026-12-09-1164-ship-status-archive-order
aliases: [1164-ship-status-archive-order]
objective: change ship-status names the change that has to be archived first, with the same sentence change ship prints, as a blocker that exits 1, before a review is recorded for a change that cannot ship yet (#1164)
intent_scope: ""
modules: [cmd_change]
stage: plan
stage_status: active
iteration: 1
callers: []
native_change: ship-status-names-the-open-change-that-ship-archives-first
pr: ""
criteria: [SHIP-4.a, SHIP-9.a, SHIP-10]
requirements: []
cases: []
design: []
files: []
observations: []
bugs: []
blockers:
  - Build, test, and accept were not walked. The change was archived before this session left intent, and chough stage advance refuses build for an archived change.
waiting_on_human: []
run_consents: []
next: "Human gate: Leif approves ship-status-names-the-open-change-that-ship-archives-first in his own words. Do not record that approval for him. Then chough change ready."
---
# change ship-status names the change that has to be archived first, with the same sentence change ship prints, as a blocker that exits 1, before a review is recorded for a change that cannot ship yet (#1164)

## Goal

change ship-status names the change that has to be archived first, with the same sentence change ship prints, as a blocker that exits 1, before a review is recorded for a change that cannot ship yet (#1164)

## Where it stands

The fix is on `fix/ship-status-archive-order`. `change ship-status` lists `pull_request_archive_sentence` as a blocker and points Next at the earlier change, before and after review. The change package is still draft. No approval was recorded.
- Walked intent, skipped design, and stopped at plan. Reaching build is refused because the change is already archived.

## Decisions and why

Authority for the edit is Leif's 2026-12-09 request to fix #1164. That is not a scope approval. `approvals.json` stays empty.

## What was verified

`cargo test --test integration ship_status -- --test-threads=8` exited 0: 15 passed, 0 failed, 815 filtered out. `cargo test --bin specsync ship_ -- --test-threads=8` exited 0: 58 passed, 0 failed, 3302 filtered out. A temp-repo dogfood of the debug binary showed `change ship zebra-guide-note --dry-run` and `change ship-status zebra-guide-note` both exit 1, before review and after, with the same sentence naming `alpha-guide-note`.

## Open threads

Archive of this SpecSync change waits on Leif. `chough change ready` cannot pass while the change is unapproved.

## Timeline

- 2026-12-09T16:14:07Z · start · intent → intent · change ship-status names the change that has to be archived first, with the same sentence change ship prints, as a blocker that exits 1, before a review is recorded for a change that cannot ship yet (#1164) ^t-0526b1
  - revision: 778a111a7caccd31e0f9fb52f61601828d84f006
  - by: unknown agent (hc t1q3)
- 2026-12-10T16:48:32Z · advance · intent → design · The ship-status blocker is already on main. This session was left at intent. ^t-ec1f2c
  - native_change: ship-status-names-the-open-change-that-ship-archives-first
  - revision: 7d9d34dbda496fcb0b696b5b4296f6b93452670b
  - by: unknown agent (hc t1q3)
- 2026-12-10T16:48:32Z · skip · design → plan · No screen change. ship-status is a CLI sentence. ^t-eeed38
  - native_change: ship-status-names-the-open-change-that-ship-archives-first
  - revision: 7d9d34dbda496fcb0b696b5b4296f6b93452670b
  - by: unknown agent (hc t1q3)
