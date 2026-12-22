---
change: ci-refuses-a-pull-request-that-still-carries-an-unfinished-chough-session
artifact: testing
---

# Testing

- `test-chough-sessions.sh`: no Chough, archived story only, untracked session, tracked session, leftover evidence, two sessions, and a folder that is not a repository.
- On main before #1209, the script fails and names all 18 sessions.
- `test-required-ci-gate.py`, `test-ci-trigger-paths.py` and `test-classify-ci-paths.sh` pass.
