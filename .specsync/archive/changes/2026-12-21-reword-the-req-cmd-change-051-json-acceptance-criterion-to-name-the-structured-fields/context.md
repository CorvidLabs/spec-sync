---
change: reword-the-req-cmd-change-051-json-acceptance-criterion-to-name-the-structured-fields
artifact: context
---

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
