---
change: read-the-public-surface-of-corvid-files-so-check-catches-undocumented-and-missing-symbols
artifact: design
---

# Design

## Public surface (export level `member`)

| Declaration at the top level of the file | Reported |
|---|---|
| `pub fn`, `pub struct`, `pub enum`, `pub effect` | Yes |
| The same without `pub` | No; it is private to its package |
| `pub` fields and methods of a `struct` | No |
| Variants of an `enum`, operations of an `effect` | No |
| `test`, `prop`, `import` | No |

Members are left out because the extractor returns a flat list of names: a spec could not say which type a `len` belongs
to. GDScript's inner classes are treated the same way.

## Export level `type`

`pub struct`, `pub enum` and `pub effect`.

## Extraction

`src/exports/corvid.rs`, `extract_exports(content: &str) -> Vec<String>`:

1. One left-to-right pass replaces comments, literals and everything inside braces with spaces. A regex cannot do this:
   block comments nest, a brace may sit in a string or a byte literal, and `"{f("}")}"` is one string with code in it.
   Code in strings is read by the same scan, up to the 64 levels the language allows.
2. One regex matches the declarations that are left.

## Registration

- `src/types.rs`: `Language::Corvid`; extension `cv`; no test-file pattern, because Corvid tests live beside the code.
- `src/exports/mod.rs`: module, dispatch, type-level pattern.
- `src/deps.rs`: Corvid has imports, so `specsync deps` says that they were not analysed. Reading them is a separate change.

## Rollout

Undocumented `pub` names become warnings, so plain `check` stays green and `check --strict` can start failing in a Corvid
project. `.cv` files count in coverage. No other project is affected. The changelog entry says so.
