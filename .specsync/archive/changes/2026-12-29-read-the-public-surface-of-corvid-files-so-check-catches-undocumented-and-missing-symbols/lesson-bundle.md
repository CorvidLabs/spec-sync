# Lesson bundle: read-the-public-surface-of-corvid-files-so-check-catches-undocumented-and-missing-symbols

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Read the public surface of Corvid files so check catches undocumented and missing symbols
- **Kind**: Feature
- **Specs**: exports, types, deps
- **Paths**: .specsync/sdd.json, CONTRIBUTING.md, Cargo.toml, README.md, SCOPE.md, changelog.d/, docs/HLD.md, site/src/content/docs/, specs/deps/, specs/exports/, specs/types/, src/deps.rs, src/exports/, src/types.rs, tests/integration/languages.rs
- **Acceptance**: An undocumented public Corvid function fails check --strict, a documented one passes, and a documented one that no longer exists fails check; pub fn, struct, enum and effect names are read, and fields, methods, variants, effect ops, comments, strings and byte literals are not, each with a unit test; every existing test and the verify lane pass.

## Evidence

- Verification commit: `73b208767de84e264807fb051e3e9465b028396c`
- Base commit: `320765ef6d79df72639f70c38d5d4314136f159d`
- Verified by: `specsync check --spec deps --spec exports --spec types`

## From the change's context.md

# Context

Corvid is a new language by CorvidLabs. Its files end in `.cv`, and SpecSync 6.6.0 does not recognise them: a spec that
documents a real Corvid function fails with "no matching export found", and a spec that omits one passes
`check --strict`. Corvid's logging package is the first one waiting for this, and its spec stays off until then.

hi: CHECK-7 already states the want. No new criterion has been captured.

## Status

The code was written before this record, on the branch of pull request 1217, and is open for review there. This record
describes it. Nothing here is approved.

## From the change's design.md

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

## From the change's testing.md

# Testing

- REQ-exports-013: 8 unit tests in `src/exports/corvid.rs` for each declaration kind, names without `pub`, members, nested
  comments, byte literals, and code inside strings.
- REQ-exports-013, `tests/integration/languages.rs`: 2 tests. An undocumented function fails `--strict`, a documented one
  passes, and a documented one that no longer exists fails.
- REQ-types-010: detection of `.cv`.
- REQ-deps-007: a spec that lists a `.cv` file makes `deps` name Corvid.
- Beyond the suite: compared with the tokens of the Corvid compiler on 196 files with `pub` added at random; all 216
  names agree.

## Where these lessons go

- `specs/exports/exports.3md`
- `specs/types/types.3md`
- `specs/deps/deps.3md`
