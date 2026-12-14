# Lesson bundle: prepare-specsync-6-4-3-package-metadata-and-release-handoff

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Prepare SpecSync 6.4.3 package metadata and release handoff
- **Kind**: Operations
- **Paths**: Cargo.toml, Cargo.lock, CHANGELOG.md, README.md, .github/workflows/ci.yml, .github/workflows/trust.yml, .github/scripts/test-validate-release-candidate.py, site/src/content/, docs/releases/6.4.3.md
- **Acceptance**: Cargo metadata and the self-built CI and Trust pins select 6.4.3. Action examples name 6.4.3. The published Action default stays 6.4.2. The changelog names the check speedup and the frontmatter memo bound. docs/releases/6.4.3.md says this version is not published and lists qualify, promote, and the later Action-default move. The version validator and its published-default tests pass on this revision.

## Evidence

- Verification commit: `4aeac6c7f12105f19486db8772cac3d59eef2f17`
- Base commit: `ba87fbfa65967825018dbcf09a032ba7a2aa8176`
- Verified by: `specsync check (no spec in scope)`

## From the change's context.md

# Context

Main already contains the check speedup (#1172) and the frontmatter memo bound (#1175, #1176). `CHANGELOG.md` on `origin/main` did not name them, and Cargo was still 6.4.2. Pull request 1177 moved those notes into a 6.4.3 section and pinned the candidate examples. The lifecycle gate then failed `specsync change audit --strict` because those paths were not covered by a change.

The published Action default stays 6.4.2 until the 6.4.3 binary exists. An annotated `v6.4.3-rc.1` is refused until this commit is an ancestor of `origin/main`. This draft is not pushed: an open change fails the archive job and skips the product lane.

## From the change's design.md

# Design

No interface or visual change. The candidate's Action examples pin `@v6.4.3` and `version: '6.4.3'`. The wrapper's omitted-input default stays the published `6.4.2` binary, and the docs table that states that default stays `6.4.2`.

## From the change's testing.md

# Testing

On `ba87fbfa`, before this draft existed:

- `python3 .github/scripts/validate-release-version.py` printed `Validated release version 6.4.3`.
- `PublishedActionDefaultTests` ran 14 tests and passed.
- `python3 .github/scripts/validate-workflow-runtime-pins.py` passed.
- GitHub Actions job `Lifecycle gate` failed: the changed paths were not covered by an active change. `test`, `audit`, `coverage`, and `spec-check` were skipped behind that failure.

After this change is approved, those three local commands are the check to record again, and `specsync change audit --strict` has to pass on the archived tip.

## Where these lessons go

This change declared no affected specs, so there is no module context to fold into.
