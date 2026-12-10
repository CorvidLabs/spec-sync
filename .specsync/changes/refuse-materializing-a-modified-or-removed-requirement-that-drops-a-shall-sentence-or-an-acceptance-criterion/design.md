---
change: refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion
artifact: design
---

# Design

There is no screen change. The check gains one flag and one refusal.

The comparison runs after the approved-base guard and before any canonical write. It collects SHALL sentences, split on `.`, `!` and `?`, and bullets under an `Acceptance Criteria` heading. A canonical item is kept when the new block still contains that text after CRLF is folded and whitespace runs collapse. Removing a requirement is a loss even when those lists are empty. The refusal quotes each lost item, names the file and the requirement id or section, and prints `specsync change check <id> --allow-loss` plus the first 12 hex characters of the definition approval digest. A matching full digest or a prefix of at least 12 hex characters lets that write proceed. A wrong or shorter value does not. The flag does not silence the changed-since-approval refusal.
