---
id: refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion
state: verifying
type: bug_fix
base_commit: 778a111a7caccd31e0f9fb52f61601828d84f006
---

# Refuse materializing a modified or removed requirement that drops a SHALL sentence or an acceptance criterion

## Intent

Refuse materializing a modified or removed requirement that drops a SHALL sentence or an acceptance criterion

## Affected Canonical Specs

- `change`
- `cli_args`
- `cmd_change`

## Acceptance Criteria

- A modified requirement that drops a SHALL sentence or an acceptance-criterion bullet is refused by name, and the canonical file is unchanged. The same check with --allow-loss set to the definition approval digest, or its first 12 hex characters, writes the block. Additions, reordering, a heading rename, and whitespace or line-ending-only differences are written. Removing a requirement is refused until that flag matches. When the canonical block changed after approval, the existing changed-since-approval refusal still wins.

## No-spec Rationale

Not applicable
