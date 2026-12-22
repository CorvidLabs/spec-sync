---
title: "Companion Files"
section: "Reference"
order: 3
---

Every canonical module spec lives beside focused companion files. Together they preserve product intent, work state, architectural context, and verification evidence without turning the executable contract into a project notebook.

```text
specs/auth/
├── auth.spec.md
├── requirements.md
├── tasks.md
├── context.md
├── auth.3md         optional context and lessons
├── testing.md
└── design.md        optional
```

## Shared frontmatter

Companions identify their canonical spec:

```markdown
---
spec: auth.spec.md
---
```

The filename, `spec` value, and module directory must agree. Companion files are permanent project context and should remain useful after the immediate change is complete.

## `requirements.md`

Requirements describe durable outcomes, not implementation tasks. New normative requirements use stable module-scoped IDs, a SHALL statement, and explicit acceptance criteria.

```markdown
---
spec: auth.spec.md
---

## Requirements

### REQUIREMENT REQ-auth-004

The authentication module SHALL let a signed-in user revoke every active session.

Acceptance Criteria

- Revocation invalidates every current refresh token owned by the user.
- A subsequent refresh attempt fails with the documented session error.
- Revoking an account with no sessions succeeds without creating state.

## Constraints

- Token material is never written to logs.

## Out of Scope

- Deleting the user account.
```

Do not check requirements off. They remain true after delivery. Change or remove them through a reviewed semantic delta so history and tombstones remain traceable.

## `tasks.md`

Tasks describe work, not truth. Keep current delivery work separate from later roadmap or debt.

```markdown
---
spec: auth.spec.md
---

## Tasks

- [x] Add session-store bulk revocation.
- [x] Add requirement-level regression coverage.

## Roadmap

- [ ] Add administrator-initiated revocation.

## Test Debt

- [ ] Add the long-running multi-region consistency fixture.
```

Verification requires selected change-workspace tasks to be complete. Canonical module task files may retain clearly categorized roadmap, test-debt, or manual work.

Use `specsync archive-tasks` to move completed canonical tasks into their archive section without erasing history.

## `context.md`

Context is the handoff surface for decisions that code and API tables cannot explain. When a
parseable `<module>.3md` exists beside the spec, briefings read its first plane for context and
later planes for lessons instead. Keep `context.md`; it is the fallback when the 3md file is
absent or cannot be parsed. From SpecSync 6.4.3, `specsync check` warns about a 3md file it cannot
read or parse, so `check --strict` fails on it.

```markdown
---
spec: auth.spec.md
---

## Key Decisions

- Bulk revocation advances a per-user session generation instead of scanning tokens.

## Files to Read First

- `src/auth/session_store.rs`
- `tests/session_revocation.rs`

## Current Status

- The generation design is active; multi-region propagation remains roadmap work.

## Notes

- Preserve fail-closed behavior when the session store is unavailable.
```

Update the active context source when an architectural decision, constraint, key file, or
current implementation status changes. Record new lessons on a later plane of `<module>.3md`
when present; otherwise use the Lessons section of `context.md`. Avoid duplicating requirements
or API rows.

## `testing.md`

Testing connects requirements and contracts to evidence.

```markdown
---
spec: auth.spec.md
---

## Automated Coverage

| Requirement | Test | Evidence |
|---|---|---|
| `REQ-auth-004` | `revokes_all_active_sessions` | Unit and integration suites |

## Manual QA

- Confirm active devices are signed out after bulk revocation.

## Edge Cases

- No active sessions
- Concurrent refresh and revocation
- Session-store timeout
```

Every requirement introduced by an active semantic delta must have the required evidence mapping for scoped verification. A mapping does not prove a test ran: `change check` validates evidence and compares specs with code but does not execute product tests. Record actual test results from CI or local execution separately; do not turn intended future coverage into a passing claim.

## Optional `design.md`

Enable design companions with:

```toml
[companions]
design = true
```

Use `design.md` for layout, component hierarchy, interaction states, tokens, accessibility decisions, and assets. Behavioral requirements still belong in `requirements.md`; implementation work still belongs in `tasks.md`.

## Relationship to change workspaces

Canonical companions describe the current module. `.specsync/changes/<change-id>/` describes a proposed delivery:

| Canonical companion | Change-workspace counterpart |
|---|---|
| `requirements.md` | Requirement additions, modifications, or removals in semantic deltas |
| `tasks.md` | Finite implementation tasks required before verification |
| `context.md` | Change-specific constraints and background |
| `testing.md` | Planned and recorded evidence for affected requirement IDs |

For new 6.x changes, `change check` materializes approved semantic deltas into canonical specs and records scoped verification. After human implementation review, run `review` and `finalize` (or `ship`) without an intervening commit. Commit the archive result on the same PR, wait for required checks, and only then merge on GitHub.

Continue with the [spec format](spec-format.md), [workflow guide](workflow.md), or [quick start](quickstart.md).
