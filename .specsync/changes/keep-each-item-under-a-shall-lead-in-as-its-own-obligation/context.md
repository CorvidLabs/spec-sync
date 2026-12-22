---
change: keep-each-item-under-a-shall-lead-in-as-its-own-obligation
artifact: context
---

# Context

Follow-up to PR #1171. corvid-agent's review of 312fd9af found that dropping an item from a list under
`The tool SHALL refuse when:` is written without a refusal; bf97e121 refused it. Reproduced on this branch after
merging main at d00f4913, where the reviewer's own test fails.

The merge also met an ID collision: main and this branch both added REQ-cmd-change-047. Main's stays.

## Status

The fix is written and tested. Leif reviews before it is pushed.
