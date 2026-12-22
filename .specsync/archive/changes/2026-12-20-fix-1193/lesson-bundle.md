# Lesson bundle: fix-1193

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 1193
- **Kind**: Feature
- **Specs**: cmd_change, change
- **Paths**: .chough/cases/cmd_change.fix-1193-review-staleness.cases.toml, specs/cmd_change/requirements.md, specs/change/requirements.md, src/change/historical_definition_digest_matches.rs, src/change/verification_ignored_paths.rs, src/change_tests/verification_ignored_paths.rs, src/commands/change.rs, tests/cmd_change.rs, tests/integration/change.rs
- **Acceptance**: after a review is recorded, committing or modifying files under .chough/sessions/ (session.md, evidence, any session bookkeeping) no longer marks the review stale; ship and finalize proceed when the reviewed files are untouched; the review staleness ignore-set equals the verification ignore-set (.chough/archive/, .chough/bugs/, .chough/sessions/)

## Evidence

- Verification commit: `34615b965d82778ffdd571962d72c79c422ede69`
- Base commit: `e646d7a1399d88e7b00c238341ce7b69c1daa3de`
- Verified by: `specsync check --spec change --spec cmd_change`

## From the change's context.md

# Context

## What led here

Jackdaw's 2026-12-19 session: `specsync change review` recorded, then any
chough command that writes `.chough/sessions/<session>/session.md` (checkpoint,
evidence add) staled the review and `ship` refused. Reopen-and-reclose with
nothing changed was the only way through.

## What a session picking this up mid-flight needs to know

- The verification staleness check already ignores `.chough/archive/`,
  `.chough/bugs/`, `.chough/sessions/` — find that ignore-set and make the
  review check read the same one (single source, so they cannot drift).
- The issue also notes the same ignore-set question applies to the
  `.specsync/sdd.json` warnings printed on every command; explicitly out of
  scope here.
- Related: chough #543 and spec-sync #1190 from the same friction wave.
- REQ allocation: cmd_change main max was 047 before fix-1190 (which claims
  048/049); this change claims REQ-cmd-change-050.

## From the change's design.md

# Design

- Single source of truth for the staleness ignore-set: the verification
  check's existing set (`.chough/archive/`, `.chough/bugs/`,
  `.chough/sessions/`) becomes the shared constant the review staleness
  comparison reads. No second list.
- Review staleness semantics otherwise unchanged: any working-tree change
  outside the ignored set stales the review; ship/finalize refuse on a stale
  review exactly as today.
- `change status` prints both ignore-sets from the same constant so equality
  is visible and testable.

## From the change's testing.md

# Testing

## Evidence per requirement

| Requirement | Evidence (commit / run) | Result |
|---|---|---|
| REQ-cmd-change-050 | red: `cargo test --locked --test cmd_change` + the three flipped/updated tests failed on unfixed code; green: same runs pass after the fix; full `cargo test --locked` under the pinned 1.89.0 toolchain (with `GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=tag.gpgsign GIT_CONFIG_VALUE_0=false` — the global gitconfig's `tag.gpgsign=true` makes the changelog fixture's plain `git tag v0.1` open an editor and deadlock a no-tty suite; pre-existing, unrelated): 4214 passed, 0 failed, 2 ignored (2026-12-19) | pass |

## Verification commands

- `cargo test --locked`
- `specsync check --strict --require-coverage 100 --force`

## Case-to-requirement binding

The case links a canonical cmd_change requirement while the change is draft;
after scope approval it re-binds to REQ-cmd-change-050 at implementing state.

## Scenarios

1. Review recorded; commit touches only `.chough/sessions/` → ship proceeds (AC1).
2. Same for `.chough/archive/`, `.chough/bugs/` (AC2).
3. Commit touches a product file → review still stales, ship refuses (AC3).
4. `change status` shows the review ignore-set equal to verification's (AC4).

## Where these lessons go

- `specs/cmd_change/cmd_change.3md`
- `specs/change/change.3md`
