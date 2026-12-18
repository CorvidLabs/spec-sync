---
change: count-each-sentence-and-a-wrapped-acceptance-bullet-on-its-own
artifact: context
---

# Context

The first guard compared words across the whole new block and only recognized the exact heading `Acceptance Criteria`. Tob writes `Acceptance Criteria:` and wraps bullets. A dropped `SHALL NOT` could be rebuilt from a later sentence. This change compares each sentence and each bullet on its own, keeps a wrapped continuation with its bullet, and treats a decimal or a short abbreviation as not ending the sentence.
