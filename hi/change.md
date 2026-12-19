---
hi: 1
families: [CHANGE]
---

# Agreeing a change

## Intent

Before anyone writes code, the change should be something a person agreed to in writing. Opening one asks a short, predictable set of questions instead of handing over a blank template, and the contract edit travels with it as a delta anyone can read. Exactly one human approval binds that agreed scope to its content, so an agent cannot quietly widen what was agreed and a later reader can see what was actually promised.

CHANGE-10 is captured from Leif's ask in Grok Bot chat t811u on 2026-11-03: "`change approve` refuses affected paths that no module owns (for example a new module's own `.spec.ts` files), with a fix that requires editing the module's files list; say which spec to edit in the error."

CHANGE-10.a, CHANGE-10.b and CHANGE-10.c quote, verbatim, the optional nits in Leif's GitHub review of #841 (review 5771062363, APPROVED, 2026-11-04 08:33 MST). On 2026-11-04 at 09:25 MST Leif said: "Yes, merge #841 and open the nits follow-up PR."

CHANGE-11 is captured from Leif's answer in a Grok Bot widget on 2026-11-04 at 7:34 AM MST (issue #843): "Confirm #843 criteria as written", choosing to "Protect only changes approved from now on". Recorded by corvid-agent.

CHANGE-12 is captured from Leif's answer in a Grok Bot widget on 2026-11-04 at 7:34 AM MST (issue #844): he chose "Both A and B" for the options, which confirms option A (send a change back for re-scoping) with these criteria. Recorded by corvid-agent.

CHANGE-7.a.1 and CHANGE-7.a.2 are captured from Leif's answer in the orc tab on 2026-11-05 at 20:42 MST (issue #880, audit D3): "Approve", for these two sentences as worded. Relayed by orc t18; recorded by the ss-s3 Claude agent.

CHANGE-12.d is captured from Leif's answer in the orc tab on 2026-11-06 at 06:1x MST (issue #914): "Ok yes I approve all", in reply to a brief that proposed this sentence as worded. Relayed by orc t18; recorded by the ss-914 Claude agent.

CHANGE-12.e is captured from Leif's answer in the orc tab on 2026-11-06 (issue #960, from the Codex review of #944): "Capture both", confirming this sentence as worded. Relayed by orc t18; recorded by the ss-960 Claude agent.

The retirement of CHANGE-6.b, CHANGE-6.d, and CHANGE-13 through CHANGE-13.d were drafted by an agent for issue #633 (audit D7) and approved by Leif in the Herdr orc tab on 2026-11-05 at 20:19 MST, relayed by orc t18: "Approve", as proposed. On whether the relay record belongs in the review digest he said "Keep it out". Recorded by claude (ss-d7).

CHANGE-13.e, CHANGE-13.f and CHANGE-13.g were drafted by an agent for issue #904 (a Codex thread on #900) and approved by Leif in the Herdr orc tab on 2026-11-06 between 06:10 and 06:19 MST, relayed by orc t18: "Ok yes I approve all", in reply to the morning brief. That approved the wording as drafted and the `specsync change repair-relays` command, and, when no copy of the original survives, removing only the damaged record instead of refusing. Recorded by claude (ss-d7).

CHANGE-13.h was drafted by an agent for issues #926, #927 and #971 (Codex threads on #900) and approved by Leif in the Herdr orc tab on 2026-11-06, relayed by orc t18: "One sentence", choosing this one-sentence wording over a two-criterion draft. Recorded by claude (ss-d7).

CHANGE-14, CHANGE-14.a and CHANGE-14.b were drafted by the agent from the SS-M05 audit findings (a bypassed incomplete-task guard left every selected test passing, and the refusal named no recovery while status repeated the check command). Leif approved them in the Herdr orc tab on 2026-11-05 at 20:20 MST ("Approve", the agent's wording, renumbered from the proposed CHANGE-13), relayed by the orc (t18). Recorded by the ss-testgaps agent.

CHANGE-14.c was drafted by the agent after a fixture showed a task reopened after a passing check being reviewed and finalized (#892). Leif approved it in the Herdr orc tab on 2026-11-05 at 20:24 MST ("Widen S6"), relayed by the orc (t18). Recorded by the ss-testgaps agent.

CHANGE-7.b is captured from Leif's answer in the orc tab on 2026-11-06 at about 17:35 MST (issue #931, from the Codex review of #901): "Capture both", for this sentence as drafted by the agent. Relayed by orc t18; recorded by the t18 worker Claude agent.

CHANGE-15, CHANGE-15.a, CHANGE-15.b and CHANGE-15.c were drafted by an agent for issue #1091, whose title is Leif's ask: "A dry run of change approve: report every refusal without writing anything". Leif approved them in a Claude Code chat with his planning session (hc t4c) on 2026-11-19 at about 05:06Z: "OK, with (a) fixed". CHANGE-15, CHANGE-15.b and CHANGE-15.c are the agent's wording as drafted. CHANGE-15.a is the wording his planning session put to him as that fix, which he chose with those words; he did not write it. CHANGE-15.b follows his choice of depth on the issue on 2026-11-18: "First problem from each check". Relayed by hc t4c through the spec-sync lead agent (ss-lead, hc t58); recorded by the ss-builder Claude agent (hc t59).

CHANGE-15.d was drafted by the agent for PR #1100 (#1091), after Leif chose on 2026-11-19 at about 14:14Z to add an optional `fix` field to the dry run, filled by the code that writes the command into each message. He approved it with the wording of that field, shown to him as the agent's draft, in a Claude Code chat with his planning session (hc t4c) on 2026-11-19 at about 14:32Z: "all as recommended, builder runs the send-back". It is the agent's wording, which he chose with those words; he did not write it. Relayed by hc t4c through the spec-sync lead agent (ss-lead, hc t58); recorded by the ss-builder Claude agent (hc t59).

CHANGE-16, CHANGE-16.a, CHANGE-16.b and CHANGE-16.c were drafted by an agent for issue #428, from Leif's choice on 2026-11-13 at about 04:04Z, "Every committed version": finalize, ship and archive refuse a change whose `approvals.json` is uncommitted or differs from `HEAD`, or where any committed version fails to extend the one before it. Leif approved the definition that carries them, with these four sentences marked as the agent's draft, in a Claude Code chat with his planning session (hc t4c) on 2026-11-19 at about 14:17Z: "Approve as written". They are the agent's wording, which he chose with those words; he did not write them. Relayed by hc t4c through the spec-sync lead agent (ss-lead, hc t58); recorded by the ss-builder Claude agent (hc t59).

CHANGE-17, CHANGE-17.a, CHANGE-17.b and CHANGE-17.c were drafted by the SpecSync agent (hc t4t) for issue #1081 (a change in CorvidLabs/starling silently deleted 28 requirements) and approved by Leif in a Claude Code chat with his planning session hc t4c on 2026-11-19 at about 14:17Z, relayed through ss-lead hc t58: "Approve as written", on the frozen definition in ss-lead/gates/1081-definition.md, where these sentences were marked as the agent's draft.

CHANGE-17.d records the SpecSync maintainer’s answer in the #1105 interview when asked which commands should report the unexplained loss of a canonical requirement after the last change was archived. The criterion preserves the maintainer’s exact answer.

## Criteria

- **CHANGE-1**  I can open a change from a plain sentence describing what I mean to do.
  - **CHANGE-1.a**  The change takes a readable identity from that sentence rather than a number I have to coordinate with anyone.
  - **CHANGE-1.b**  Opening a change that repeats one already in flight is refused.
  - **CHANGE-1.c**  That refusal names the change already holding the description.
- **CHANGE-2**  Opening a change asks a short, predictable set of questions instead of handing me a blank template.
- **CHANGE-3**  The documents a change must produce follow its risk, so a typo fix does not drag a design document behind it.
- **CHANGE-4**  A change says up front what it is allowed to touch.
  - **CHANGE-4.a**  It names the contracts it will alter.
  - **CHANGE-4.b**  It names the paths in the code it will touch.
  - **CHANGE-4.c**  A change that claims it alters no contract has to say why.
- **CHANGE-5**  The contract edit travels with the change as a delta I can read: what is added, what is changed, what is retired.
  - **CHANGE-5.a**  Every new or changed requirement points at the evidence that will prove it.
  - **CHANGE-5.b**  Two live changes editing the same part of the same contract is a conflict I hear about early, not at merge.
- **CHANGE-6**  Exactly one human approval stands between an agreed change and the work starting.
  - **CHANGE-6.a**  That approval is bound to the content it approved, so later edits cannot ride on it.
  - **CHANGE-6.c**  Changing the agreed intent, contract, criteria or scope costs a fresh approval; getting on with the implementation does not.
  - **CHANGE-6.d**  An approval tells me it matches the content it approved and nothing more; the name on it is a claim, not proof of who gave it.
- **CHANGE-7**  At any moment I can ask what state a change is in and be told the single next thing to do.
  - **CHANGE-7.a**  I am told whether it is safe to walk away and clear my head, or what to write down first.
    - **CHANGE-7.a.1**  A change whose archive fails its integrity check is never called safe to walk away from.
    - **CHANGE-7.a.2**  I am told the exact command that restores that archive from trusted history, and once it is restored I am told it is safe again.
  - **CHANGE-7.b**  A name that comes from my repository is shown as plain text: it cannot add lines or terminal commands to what status tells me.
- **CHANGE-8**  I can see every change in flight at once, without opening them one by one.
- **CHANGE-9**  I can declare that one change has to land before another, so the order is not folklore.
- **CHANGE-10**  When `change approve` refuses an affected path that no module owns, the error says which spec to edit.
  - **CHANGE-10.a**  `ownership_hint` picks the first declared spec even at depth 0, so `lib/new.ts` can be pointed at `specs/billing/billing.spec.md`. Guard on `depth > 0` and fall back to the generic message.
  - **CHANGE-10.b**  The first-pass walk returns the first undeclared spec that lists the path, in `read_dir` order. That order isn't deterministic across platforms. Collect every match and sort.
  - **CHANGE-10.c**  Missing tests: the depth-0 fallback, `src/foo` vs `src/foobar`, a glob entry, and the `_ =>` arm.
- **CHANGE-11**  A change approved against older contract text never silently overwrites newer text another change put there.
  - **CHANGE-11.a**  Checking that change stops and names the requirement or section whose text moved.
  - **CHANGE-11.b**  The project health check (audit) reports the same problem before anything is lost.
  - **CHANGE-11.c**  The message tells me the way forward: rewrite the change onto the current text and approve it again.
- **CHANGE-12**  When a change's scope turns out wrong after approval, I can send it back to be re-scoped instead of deleting it by hand.
  - **CHANGE-12.a**  Sending it back needs a named person and a reason, and both stay in the change's history.
  - **CHANGE-12.b**  Sending it back cancels its approval, so the new scope needs a fresh one.
  - **CHANGE-12.c**  Nothing already recorded about the change is lost.
  - **CHANGE-12.d**  A change I send back after it was reviewed can be reviewed again once it is approved again, and the earlier review stays in its history.
  - **CHANGE-12.e**  After I send a change back, it needs a fresh review before it can ship, even when its scope comes back unchanged.
- **CHANGE-13**  When an agent records a decision a person made somewhere else, I can see who decided, their exact words, where they said it, and which agent wrote it down.
  - **CHANGE-13.a**  That record is optional, so a person approving at their own terminal is not asked for one.
  - **CHANGE-13.b**  The change's status shows it beside the approval or review it belongs to.
  - **CHANGE-13.c**  The status says plainly that the record is a claim too, not proof that the person decided.
  - **CHANGE-13.d**  A record missing one of those details is refused before anything is written, and the refusal says which detail is missing.
  - **CHANGE-13.e**  When one of those records is damaged, I am told one command that repairs it, whether or not it has been committed yet.
  - **CHANGE-13.f**  That repair puts the original back when a copy of it still exists, and otherwise removes only the damaged record, never the approval or review it belongs to.
  - **CHANGE-13.g**  The repair tells me what it put back and what it removed.
  - **CHANGE-13.h**  One of those records never changes what an approval, review or check decides, so an older SpecSync that drops it can still reopen and finish the change.
- **CHANGE-14**  A change cannot pass its check while any of its tasks is still open.
  - **CHANGE-14.a**  The refusal names each open task and the command to run once it is done.
  - **CHANGE-14.b**  The change's status names that same way forward instead of telling me to run the check again.
  - **CHANGE-14.c**  A task reopened after a passing check stops the change from being reviewed or finalized until it is done again.
- **CHANGE-15**  Before I ask for an approval, I can find out whether `change approve` would accept the change, and nothing is written when I ask.
  - **CHANGE-15.a**  It never disagrees with the real approval, because it runs the approval's own checks; when an interrupted write is waiting, it says so instead of guessing.
  - **CHANGE-15.b**  One run tells me the first problem from each check, and which checks it could not run yet.
  - **CHANGE-15.c**  Another tool can read the answer, one entry per refusal.
  - **CHANGE-15.d**  When a refusal names a command that fixes it, another tool gets that command on its own, and is told when it still has a blank to fill in.
- **CHANGE-16**  A change is archived only with approvals that Git history holds.
  - **CHANGE-16.a**  An approval edited after its commit, or never committed, stops the archive, and I am told how to put it back.
  - **CHANGE-16.b**  A commit that rewrites or drops an earlier approval, reopening or send-back stops the archive, and I am told which commit did it.
  - **CHANGE-16.c**  What the tool itself writes to that file never stops it: a reopen, a send-back and fresh approval, a repaired relay, a migration's backfill.

- **CHANGE-17**  A change never deletes a requirement nobody agreed to remove.
  - **CHANGE-17.a**  Checking, verifying or shipping a change on a branch that lost a requirement without an approved removal stops, and names every lost requirement.
  - **CHANGE-17.b**  The project health check (audit) reports the same loss.
  - **CHANGE-17.c**  The message tells me how to put each requirement back, or how to remove it on purpose.
  - **CHANGE-17.d**  Both `change audit` and `check --strict`, so projects running either command catch the loss
- **CHANGE-18**  a pull request with no SpecSync change workspace is reported distinctly by the archive gate, not with the all-archived sentence

## Retired

  - **CHANGE-6.b**  A coding agent can never grant that approval to itself.
    retired: An approval records the name it is given; nothing local can tell a person from an agent typing that name (audit D7, #633). Replaced by CHANGE-6.d.
