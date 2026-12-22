---
change: read-the-public-surface-of-gdscript-files-so-check-catches-undocumented-and-missing-symbols
artifact: research
---

# Research

- Observed on 6.4.4: a spec documenting a real GDScript function fails, and one omitting it passes `check --strict`.
- Jackdaw at 56bd61e4: strict check passes 34 of 34 specs today. A scratch prototype of the design's rules read 258
  scripts and found 2,678 undocumented symbols across 31 specs (1,584 without test scripts) and no new errors.
- Jackdaw on 6.4.4 with `export_level = "type"`: 82 errors in four specs that are not GDScript.
- `tree-sitter-gdscript`: MIT, crate 6.1.0 (2025-11-03), repository pushed 2026-10-21.
- Declaration forms in Jackdaw include `static var` (11) and inner classes (23); no unnamed enums.
