# Lesson bundle: reword-the-req-cmd-change-051-json-acceptance-criterion-to-name-the-structured-fields

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Reword the REQ-cmd-change-051 json acceptance criterion to name the structured fields
- **Kind**: Documentation
- **Specs**: cmd_change
- **Paths**: specs/cmd_change/requirements.md
- **Acceptance**: The REQ-cmd-change-051 AC and its prose no longer claim --json carries the sentence distinction; they name the structured fields (--json carries archive_carried, workspace state, blockers) from which the distinction is derivable. Spec text only; no code change.

## Evidence

- Verification commit: `d83dcddf432c817e5ee61ed3fad29e0f445c4000`
- Base commit: `552c873c5f993c12cd133bce43947ee09b7c3906`
- Verified by: `specsync check --spec cmd_change`

## From the change's context.md

# Context

Leif's spec-owner call from the 13:40 MT batch answer (pi chat 01a289c2 via
t1x6): REQ-cmd-change-051's prose and its last AC said "`--json` carries the
same distinction", but `change status` prints the distinction as a text-mode
sentence only — `--json` output carries the structured fields
(`archive_carried`, workspace state, blockers) from which the distinction is
derivable, not the sentence. This change rewords the prose and the AC to say
that. Spec text only; no code changes; rides the 6.5.0 release-prep window.

## Status
Approved (relayed claim citing the batch answer), verified, archived on the
release-prep PR.

## From the change's testing.md

# Testing

## Requirement evidence

| Requirement | Evidence |
|-------------|----------|
| REQ-cmd-change-051 | Spec text only: `specsync check --strict` and `specsync change audit` green on the reworded requirement at this HEAD; no code changed, so the behavioral suites are untouched (full suite green at the #1200/#1199 merge receipts, 4226/0 and 4228/0). |

## Environment

local; no external services; spec text only.

## Where these lessons go

- `specs/cmd_change/cmd_change.3md`
