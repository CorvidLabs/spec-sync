# Lesson bundle: fix-1190

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 1190
- **Kind**: Feature
- **Specs**: cmd_change, change
- **Paths**: .chough/cases/cmd_change.fix-1190-affected-paths.cases.toml, specs/change/requirements.md, specs/cmd_change/requirements.md, src/change/approval_checks.rs, src/change/sdd_version.rs, src/change/validate_loaded_change.rs, src/change_tests/approval_dry_run.rs, src/change_tests/approve_rejects_a_declared_path_owned_by_an_undeclared_module.rs, src/change_tests/semantic_application_resolves_registry_backed_canonical_paths.rs, src/change_tests/verification_ignored_paths.rs, src/commands/change.rs, tests/cmd_change.rs
- **Acceptance**: change new and change ready refuse (or ready names a finding) when an affected_paths entry is not an existing repo-relative path or an explicitly allowed directory prefix, quoting the offending entry; ship-status runs the same meaningful-paths-vs-affected-paths coverage comparison that audit runs and reports ready to finalize only when coverage passes; a prose-looking entry (spaces, semicolons, parentheses) draws an explicit warning at approve/check

## Evidence

- Verification commit: `820c6d1a46aeacc007e699f3ec145c27b1c7c76e`
- Base commit: `e646d7a1399d88e7b00c238341ce7b69c1daa3de`
- Verified by: `specsync check --spec change --spec cmd_change`

## From the change's context.md

# Context

## What led here

2026-12-19, two sessions in one day:

1. Caught pre-ship: a release-ops change listed docs paths that do not exist
   (the real files live under `site/src/content/`); `ship-status` said "ready
   to finalize" and only a self-initiated `change audit --strict` named the
   gap.
2. Caught post-ship: affected_paths recorded as a prose sentence; the archive
   tip pushed, CI's Lifecycle gate failed on the archive commit, and the
   repair required editing the archived change's state.json plus a repair
   commit.

## What a session picking this up mid-flight needs to know

- The coverage comparison already exists in `change audit --strict`
  (meaningful changed paths vs affected_paths). The fix reuses it in
  ship-status; do not write a second implementation.
- Path validation must accept existing directory prefixes (e.g.
  `site/src/content/`) — real repos declare prefixes, not only files.
- Archived changes are immutable intent; validation applies at new/ready and
  audit/ship-status reads, never as a rewrite of archived records.
- Related: chough #543 (the chough-side sibling friction), spec-sync #1193
  (review staleness) — same 2026-12-19 wave.
- REQ allocation: spec-sync main max is REQ-change-177 (verified); this change
  adds REQ-change-178 and REQ-cmd-change-048/049 (cmd_change max was 047).

## From the change's design.md

# Design

## Path-shape validation (REQ-change-178 / REQ-cmd-change-048)

- Resolution rules, in order: exact existing repo-relative file → pass;
  existing directory prefix (entry ends with `/` and the directory exists) →
  pass; otherwise → refuse at `change new`, finding at `change ready`,
  quoting the entry.
- Prose heuristic (warning only, never a refusal): entry contains a space
  followed by a lowercase word, a semicolon, or a parenthesis → warn at
  approve/check as `affected_paths entry looks like prose, not a path: '<entry>'`.
- No persistence changes; validation reads the repo tree and the change's own
  state.json.

## Ship-status coverage (REQ-cmd-change-049)

- `change ship-status` calls the same internal comparison `change audit
  --strict` uses (meaningful changed paths vs affected_paths). On failure it
  appends audit's sentence as a blocker, sets `ready_to_finalize: false`, and
  exits 1. On success nothing changes in ship-status output.
- Single implementation: audit keeps its behavior; ship-status reuses the
  function, so the two can never disagree.

## Data flow

`change new` → validate entries → refuse/record. `change ready` → same
validation as findings. `approve`/`check` → prose warning. `ship-status` →
coverage comparison → blockers + exit code.

## From the change's testing.md

# Testing

## Evidence per requirement

| Requirement | Evidence (commit / run) | Result |
|---|---|---|
| REQ-change-178 | failing-first test + green run | pending |
| REQ-cmd-change-048 | failing-first test + green run | pending |
| REQ-cmd-change-049 | failing-first test + green run | pending |

## Verification commands

- `cargo test --locked`
- `specsync check --strict --require-coverage 100 --force`

## Case-to-requirement binding

Cases link canonical requirements while the change is draft; after scope
approval (native state implementing/verifying) they re-bind to
REQ-cmd-change-048/049 and REQ-change-178, which materialize at check.

## Scenarios

1. `change new` with a non-path affected_paths entry refuses quoting the entry (AC1).
2. `change ready` on a draft with such an entry names the finding (AC2).
3. Ship-status on a change with uncovered meaningful paths exits 1 with audit's sentence; `ready_to_finalize` false (AC3).
4. A prose-looking entry warns at approve/check (AC4).
5. Real files and allowed directory prefixes pass (AC5).

## Where these lessons go

- `specs/cmd_change/cmd_change.3md`
- `specs/change/change.3md`
