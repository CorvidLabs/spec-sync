---
change: ci-refuses-a-pull-request-that-still-carries-an-unfinished-chough-session
artifact: design
---

# Design

The script reads the Git index, not the disk, because only tracked files merge. It fails when Git fails.
