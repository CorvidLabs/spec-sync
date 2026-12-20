---
kind: session
id: 2026-12-20-fix-1191
aliases: [fix-1191]
objective: "Fix spec-sync #1191: the zero-change warning ('no SpecSync change workspace on this pull request...') also fires on the archive tip of a PR that DID carry a change — after ship the workspace lives in .specsync/archive/ and rows come back empty, so the sentence advises product-code PRs to add a change they demonstrably had. The warning must distinguish archives added by this PR (.specsync/archive/ diff) from no-change-ever-present PRs; only the latter gets the add-a-change advice. Cites the #1189 codex-code-review P2 finding."
intent_scope: ""
modules: []
stage: intent
stage_status: active
iteration: 1
callers: []
native_change: ""
pr: ""
criteria: []
requirements: []
cases: []
design: []
files: []
observations: []
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
---
# Fix spec-sync #1191: the zero-change warning ('no SpecSync change workspace on this pull request...') also fires on the archive tip of a PR that DID carry a change — after ship the workspace lives in .specsync/archive/ and rows come back empty, so the sentence advises product-code PRs to add a change they demonstrably had. The warning must distinguish archives added by this PR (.specsync/archive/ diff) from no-change-ever-present PRs; only the latter gets the add-a-change advice. Cites the #1189 codex-code-review P2 finding.

## Goal

Fix spec-sync #1191: the zero-change warning ('no SpecSync change workspace on this pull request...') also fires on the archive tip of a PR that DID carry a change — after ship the workspace lives in .specsync/archive/ and rows come back empty, so the sentence advises product-code PRs to add a change they demonstrably had. The warning must distinguish archives added by this PR (.specsync/archive/ diff) from no-change-ever-present PRs; only the latter gets the add-a-change advice. Cites the #1189 codex-code-review P2 finding.

## Where it stands

## Decisions and why

## What was verified

## Open threads

## Timeline

- 2026-12-20T05:26:52Z · start · intent → intent · Fix spec-sync #1191: the zero-change warning ('no SpecSync change workspace on this pull request...') also fires on the archive tip of a PR that DID carry a change — after ship the workspace lives in .specsync/archive/ and rows come back empty, so the sentence advises product-code PRs to add a change they demonstrably had. The warning must distinguish archives added by this PR (.specsync/archive/ diff) from no-change-ever-present PRs; only the latter gets the add-a-change advice. Cites the #1189 codex-code-review P2 finding. ^t-8c4234
  - revision: e646d7a1399d88e7b00c238341ce7b69c1daa3de
  - by: unknown agent (hc t27g)
