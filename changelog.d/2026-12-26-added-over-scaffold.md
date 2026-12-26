- A delta can write a new module's contract as `## ADDED` sections. A section that still holds only the text
  `specsync scaffold` put there, or nothing, is filled in instead of refused. Every other existing block an `## ADDED`
  item meets is named in one refusal, now at `change approve` and its dry run as well as at `change check`
  (REQ-change-added-over-scaffold-001, REQ-generator-scaffold-text-001, #1198).
