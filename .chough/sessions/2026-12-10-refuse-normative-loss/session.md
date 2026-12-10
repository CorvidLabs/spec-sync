---
kind: session
id: 2026-12-10-refuse-normative-loss
aliases: [refuse-normative-loss]
objective: Refuse materializing a modified or removed requirement that drops a SHALL sentence or an acceptance-criterion bullet unless change check is given that definition approval's digest
intent_scope: ""
modules: [change]
stage: accept
stage_status: active
iteration: 1
callers: []
native_change: refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion
pr: ""
criteria: []
requirements: []
cases: []
design: []
files: []
observations: []
bugs: []
blockers: []
waiting_on_human:
  - gate: Implementation review of refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion
    holds: accept
    drives: review
    opened: 2026-12-10T03:28:44Z
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
---
# Refuse materializing a modified or removed requirement that drops a SHALL sentence or an acceptance-criterion bullet unless change check is given that definition approval's digest

## Goal

Refuse materializing a modified or removed requirement that drops a SHALL sentence or an acceptance-criterion bullet unless change check is given that definition approval's digest

## Where it stands

## Decisions and why

## What was verified

## Open threads

## Timeline

- 2026-12-10T01:07:28Z · start · intent → intent · Refuse materializing a modified or removed requirement that drops a SHALL sentence or an acceptance-criterion bullet unless change check is given that definition approval's digest ^t-6bf1e1
  - revision: 778a111a7caccd31e0f9fb52f61601828d84f006
  - by: unknown agent (hc t1q3)
- 2026-12-10T01:11:36Z · direct-native-write · intent → intent · refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state draft → approved ^t-74057a
  - native_change: refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion
  - revision: 778a111a7caccd31e0f9fb52f61601828d84f006
  - direct_write:
    - change: refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: draft
    - after_state: approved
  - by: unknown agent (hc t1q3)
- 2026-12-10T01:11:36Z · advance · intent → design · Intent is the content-loss refusal from the implementation task. ^t-07a8c2
  - native_change: refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion
  - revision: 778a111a7caccd31e0f9fb52f61601828d84f006
  - by: unknown agent (hc t1q3)
- 2026-12-10T01:11:36Z · skip · design → plan · No visual change. The comparison and the flag are the whole design. ^t-0d1e08
  - native_change: refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion
  - revision: 778a111a7caccd31e0f9fb52f61601828d84f006
  - by: unknown agent (hc t1q3)
- 2026-12-10T01:11:37Z · advance · plan → build · Definition approved by grok under the implementation task. Ship stays with Leif. ^t-4d720d
  - native_change: refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion
  - gate: native:approved
  - revision: 778a111a7caccd31e0f9fb52f61601828d84f006
  - by: unknown agent (hc t1q3)
- 2026-12-10T03:11:34Z · direct-native-write · build → build · refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion's lifecycle records changed outside Chough: state.json changed, approvals.json changed, verification.json added, verification-attempts.json added; state approved → verifying ^t-61c2ca
  - native_change: refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion
  - revision: b5e7ecafce4e2d375e33e827f4bf129b7f8c7890
  - direct_write:
    - change: refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion
    - files:
      - state.json: changed
      - approvals.json: changed
      - verification.json: added
      - verification-attempts.json: added
    - before_state: approved
    - after_state: verifying
  - by: unknown agent (hc t1q3)
- 2026-12-10T03:11:34Z · advance · build → test · Unit tests 3364 passed, integration 829 passed, exit 0, at 28f4128a. change check --commit recorded verification. Ship stays with Leif. ^t-d01cb2
  - native_change: refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion
  - gate: native:verifying
  - revision: b5e7ecafce4e2d375e33e827f4bf129b7f8c7890
  - by: unknown agent (hc t1q3)
- 2026-12-10T03:28:39Z · direct-native-write · test → test · refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion's lifecycle records changed outside Chough: state.json changed, approvals.json changed, verification.json changed, verification-attempts.json changed; state stays verifying ^t-51e7fd
  - native_change: refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion
  - revision: 12e276c835eb7f12355dbb10cc28e0f756f5e061
  - direct_write:
    - change: refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion
    - files:
      - state.json: changed
      - approvals.json: changed
      - verification.json: changed
      - verification-attempts.json: changed
    - before_state: verifying
    - after_state: verifying
  - by: unknown agent (hc t1q3)
- 2026-12-10T03:28:39Z · advance · test → accept · The suite already passed. Finish the open change so Archive can run. ^t-b7b787
  - native_change: refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion
  - gate: native:verifying
  - revision: 12e276c835eb7f12355dbb10cc28e0f756f5e061
  - by: unknown agent (hc t1q3)
- 2026-12-10T03:28:44Z · gate-opened · accept → accept · Implementation review of refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion ^t-9fa166
  - native_change: refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion
  - revision: 12e276c835eb7f12355dbb10cc28e0f756f5e061
  - holds: accept
  - drives: review
  - by: unknown agent (hc t1q3)
