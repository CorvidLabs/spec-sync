- `change check` refuses to write a `## MODIFIED` requirement or section that drops a SHALL sentence or an acceptance
  criterion, and refuses to remove a requirement, unless `--allow-loss <digest>` names the definition approval. Each item
  of a list under a SHALL sentence counts as part of it, so dropping one is refused too
  (REQ-change-normative-loss-001, REQ-cmd-change-052).
