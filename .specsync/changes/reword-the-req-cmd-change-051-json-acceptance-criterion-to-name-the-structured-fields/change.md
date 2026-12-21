---
id: reword-the-req-cmd-change-051-json-acceptance-criterion-to-name-the-structured-fields
state: verifying
type: documentation
base_commit: 552c873c5f993c12cd133bce43947ee09b7c3906
---

# Reword the REQ-cmd-change-051 json acceptance criterion to name the structured fields

## Intent

reword the REQ-cmd-change-051 json acceptance criterion to name the structured fields

## Affected Canonical Specs

- `cmd_change`

## Acceptance Criteria

- The REQ-cmd-change-051 AC and its prose no longer claim --json carries the sentence distinction; they name the structured fields (--json carries archive_carried, workspace state, blockers) from which the distinction is derivable. Spec text only; no code change.

## No-spec Rationale

Spec-owner call from Leif's batch answer (13:40 MT via t1x6): the archive/no-change distinction lives in text mode; --json carries structured fields, not the sentence.
