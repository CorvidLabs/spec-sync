---
change: leave-files-git-ignores-out-of-spec-coverage
artifact: context
---

# Context

Issue #1187, seen in Jackdaw on 2026-12-19. The worktree setup copies a Godot MCP addon into the tree. Git ignores it, but
coverage counted it, so the verify lane failed in every worktree with an editor configured and passed in CI, where the
file does not exist.
