---
change: read-the-public-surface-of-gdscript-files-so-check-catches-undocumented-and-missing-symbols
artifact: plan
---

# Plan

## Approach

Add one regex-based extractor and register it, following the design.

## Out of scope

Import analysis for GDScript, a tree-sitter backend, scene and resource files, edits to Jackdaw, a per-language export
level, and the Crystal comment regex.

## Steps

1. Obtain scope approval from Leif.
2. Add the extractor with its unit tests, then the registration.
3. Add the integration tests.
4. Update specs, README, CONTRIBUTING, Cargo.toml, HLD and site docs from 33 to 34 languages; add a changelog.d entry.
5. Run the verify lane, then the new build against a local copy of Jackdaw, and report.
6. Open a pull request. A person reviews and merges.

## Risks

- Strict Godot projects fail on upgrade (see Rollout in design.md).
- Projects without `source_extensions` start counting `.gd` files, including third-party `addons/`, in coverage.

## Constraints consulted

- exports: blank strings, then comments, before matching.
- deps: disclose files whose imports were not read.

## Proposed answers, for Leif to confirm at approval

1. Ships in a minor release, with a strict-mode upgrade warning in the changelog.
2. Test scripts listed in a spec's `files:` are checked, as in other languages.
3. Inner classes are name-only, and enum values are left out.
4. `static var` is public.
5. `.specsync/sdd.json` gains `cargo test exports::gdscript::` in its `exports` commands.

Leif said on 2026-12-22 that the decisions are all theirs for this change. That is not a scope approval.
