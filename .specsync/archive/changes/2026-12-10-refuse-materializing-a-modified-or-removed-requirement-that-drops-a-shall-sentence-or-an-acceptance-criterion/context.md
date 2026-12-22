---
change: refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion
artifact: context
---

# Context

`change check` materializes a `## MODIFIED` delta by replacing the whole requirement or section with the delta body. `ensure_approved_delta_bases_current` refuses when that canonical block changed after approval. It does not compare the new body with the normative sentences already in the block. A short approved body can delete SHALL sentences and acceptance-criterion bullets, and the spec check still passes because the file then matches the short delta.

The reports are the reviews on CorvidLabs/tob pull requests 105, 107 and 109: materialization deleted SHALL sentences and acceptance-criterion bullets from `specs/core/requirements.md` `REQ-core-54`, and verification stayed green.

The guard compares the block about to be written with the current canonical block and refuses lost SHALL sentences and acceptance-criterion bullets. Removing a whole requirement always needs the same escape hatch. The hatch is `change check <id> --allow-loss <digest>`, where the digest is the effective definition approval's digest. It does not bypass the changed-since-approval refusal.

Work is on a branch from `origin/main` at `778a111a`. The version in `Cargo.toml` stays put. Nothing is pushed and no pull request is opened from this change; the ship gate stays with Leif.
