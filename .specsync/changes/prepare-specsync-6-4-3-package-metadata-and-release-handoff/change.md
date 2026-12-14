---
id: prepare-specsync-6-4-3-package-metadata-and-release-handoff
state: verifying
type: operations
base_commit: ba87fbfa65967825018dbcf09a032ba7a2aa8176
---

# Prepare SpecSync 6.4.3 package metadata and release handoff

## Intent

Prepare SpecSync 6.4.3 package metadata and release handoff

## Affected Canonical Specs

- None

## Acceptance Criteria

- Cargo metadata and the self-built CI and Trust pins select 6.4.3. Action examples name 6.4.3. The published Action default stays 6.4.2. The changelog names the check speedup and the frontmatter memo bound. docs/releases/6.4.3.md says this version is not published and lists qualify, promote, and the later Action-default move. The version validator and its published-default tests pass on this revision.

## No-spec Rationale

The patch release packages fixes already merged on main. It changes version metadata, Action example pins, the changelog, and the release-candidate validator fixtures. It does not change a canonical spec. The published Action default stays 6.4.2 until that binary exists.
