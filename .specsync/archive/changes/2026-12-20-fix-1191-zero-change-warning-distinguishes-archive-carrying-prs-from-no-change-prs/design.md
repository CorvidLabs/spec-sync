---
change: fix-1191-zero-change-warning-distinguishes-archive-carrying-prs-from-no-change-prs
artifact: design
---

# Design decisions

- Detection by PR-diff path prefix (.specsync/archive/) — cheapest sufficient signal, mirrors #1189's reviewer suggestion.
- New sentence stays in the same exit-0 family: informational, never blocking.
- Parity enforced by tests on both surfaces rather than a shared generator (the shell script must stay standalone).
