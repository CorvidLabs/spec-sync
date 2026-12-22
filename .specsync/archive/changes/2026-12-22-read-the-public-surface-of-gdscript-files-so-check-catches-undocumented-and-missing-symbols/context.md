---
change: read-the-public-surface-of-gdscript-files-so-check-catches-undocumented-and-missing-symbols
artifact: context
---

# Context

CorvidLabs builds its games in Godot, and SpecSync does not recognise `.gd`. On 6.4.4 a spec that documents a real
GDScript function fails with "no matching export found", and a spec that omits one passes `check --strict`.
No issue, branch or pull request for GDScript existed on 2026-12-22.

Jackdaw already lists `gd` in `source_extensions`, so its scripts count towards coverage today; only their symbols are
unread. Its GDScript specs describe the API in prose, so no GDScript symbol is documented in a table.

hi: CHECK-7 already states the want. No new criterion has been captured.

## Status

Draft. Scope, design, deltas and proposed answers are written; nothing is approved and no product code exists.
