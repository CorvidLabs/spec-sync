---
change: refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion
artifact: docs
---

# Docs

`change check` refuses, before it writes, when a modified block would drop a SHALL sentence or an acceptance-criterion bullet, and when a requirement is removed. The message quotes the lost text and gives the command that proceeds:

`specsync change check <id> --allow-loss <digest>`

`<digest>` is the definition approval digest, or its first 12 hex characters. The flag is the record that a person accepted that narrowing. It does not override a refusal that the canonical block changed after approval. Additions, reordering, a renamed heading, and whitespace or line-ending differences are not a loss.

The site's delta page is unchanged in this change. The requirement text is the contract.
