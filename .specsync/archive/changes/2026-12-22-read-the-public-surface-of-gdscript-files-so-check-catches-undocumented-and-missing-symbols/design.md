---
change: read-the-public-surface-of-gdscript-files-so-check-catches-undocumented-and-missing-symbols
artifact: design
---

# Design

## Public surface (export level `member`)

| Declaration at the top level of the script | Reported |
|---|---|
| `class_name`, `signal`, `func`, `static func`, named `enum`, `const`, `var` | Yes |
| `static var` | Yes (not in the brief; it is a public variable) |
| `@export`, `@onready` and any other annotation before one of these, on the same line or lines above | Yes |
| Inner `class` | Name only; its members are not reported |
| Values of a named or unnamed `enum` | No |
| Any name starting with `_` | No |
| Anything indented, including locals and property `get`/`set` bodies | No |

Members of inner classes are left out because the extractor returns a flat list of names: two classes with `start()`
would become one symbol, and a spec could not say which it documents. Python's regex extractor does the same.

## Export level `type`

`class_name`, inner `class` and named `enum`. A script with none of these reports nothing at this level.

## Extraction

`src/exports/gdscript.rs`, `extract_exports(content: &str) -> Vec<String>`:

1. One left-to-right pass replaces comments and string contents with spaces and keeps line breaks. It covers `'`, `"`,
   triple-quoted, and `r"..."` strings. A regex alone cannot do this safely, because `#` can sit inside a string and a
   quote can sit inside a comment. `src/deps.rs` already does this for Rust.
2. A second pass tracks bracket depth, so continuation lines of a multi-line signature, array or dictionary are never
   read as declarations.
3. One regex matches declarations at column 0 and bracket depth 0, after optional annotations and `static`.

`crystal.rs` is the model for layout only. Its comment regex (`#.*$` without multi-line mode) matches at most a comment
on the final line, so it must not be copied.

## Registration

- `src/types.rs`: `Language::GDScript`; extension `gd`; test patterns `test_`, `_test.gd`, `Test.gd`. Directories named
  `test` or `tests` are already excluded for every language.
- `src/exports/mod.rs`: module, regex dispatch, type-level pattern.
- `src/deps.rs`: `language_has_import_concept` is an exhaustive match, so the build fails without an answer. Answer
  `true`: `preload`, `load` and `extends "res://..."` name other scripts. `specsync deps` then says GDScript imports were
  not checked. Reading those imports is a separate change.

## Tree-sitter

Not now. `tree-sitter-gdscript` is maintained (MIT; crate 6.1.0 from 2025-11-03; repository pushed 2026-10-21). It
parses nesting properly, but adds a C grammar to every build, its published crate is a year behind its repository, and
the regex path is needed anyway as the default and fallback. The rules above need only top-level lines. Revisit it if
inner-class members come into scope.

## Rollout

Reading `.gd` turns silence into findings. Undocumented symbols are warnings, so plain `check` stays green and
`check --strict` fails. A documented name that does not exist is an error in both.

Estimate for Jackdaw at 56bd61e4, from a scratch prototype of these rules, not from a build:

- 258 scripts read through 31 of its 34 specs; 0 new errors; 31 specs would fail `--strict`.
- 2,678 undocumented symbols, of which 1,584 remain if test scripts are taken out of `files:`.
- Coverage would count 144 files instead of 258, because `godot/tests/` becomes recognised as tests.

`export_level = "type"` is not a stepping stone for Jackdaw: it applies to the whole project, and on 6.4.4 it already
produces 82 errors in its four JavaScript and workflow specs.

Proposed order: ship in a minor release whose changelog says strict Godot projects may start failing; Jackdaw stays on
its current version until a Jackdaw change documents its scripts, then upgrades.
