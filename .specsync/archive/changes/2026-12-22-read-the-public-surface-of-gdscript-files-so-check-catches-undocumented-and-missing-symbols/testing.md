---
change: read-the-public-surface-of-gdscript-files-so-check-catches-undocumented-and-missing-symbols
artifact: testing
---

# Testing

Planned; none of these exist yet.

- REQ-exports-012, unit tests in `src/exports/gdscript.rs`: each declaration kind; underscore names; annotations on the
  same line and above, including arguments containing brackets; typed and untyped; multi-line signatures; comments;
  declarations inside every string form; no `class_name`; inner classes; enum values; property accessors.
- REQ-exports-012, type level: only `class_name`, inner classes and named enums.
- REQ-exports-012, `tests/integration/languages.rs`: undocumented function fails `--strict`; documented function passes;
  documented function that no longer exists fails.
- REQ-types-009: detection, extensions and test-file patterns.
- REQ-deps-006: a spec listing a `.gd` file makes `deps` disclose GDScript.
