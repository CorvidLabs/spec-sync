---
change: read-the-public-surface-of-corvid-files-so-check-catches-undocumented-and-missing-symbols
artifact: plan
---

# Plan

## Approach

One extractor in the style of the GDScript one, registered in the three places that list languages.

## Out of scope

Import analysis for Corvid, members of types, and a tree-sitter backend.

## Steps

1. Extractor, registration, unit and integration tests. Done on the branch.
2. Specs, docs, language count from 34 to 35, changelog.d entry. Done on the branch.
3. Obtain scope approval from 0xLeif.
4. Run the scoped check and the verify lane.
5. A person reviews the change; then ship it on the same pull request.

## Risks

- Strict Corvid projects can fail on upgrade (see Rollout in design.md).
- `.cv` is not used by another language that SpecSync reads. A project with other `.cv` files would have them counted in
  coverage unless it sets `source_extensions`.

## Constraints consulted

- exports: blank strings and comments before matching.
- deps: disclose files whose imports were not read.

## Proposed answers, to confirm at approval

1. Ships in a minor release, with the strict-mode warning in the changelog.
2. Members, variants and effect operations are left out.
3. `.specsync/sdd.json` gains `cargo test exports::corvid::` in its `exports` commands.
