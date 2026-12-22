# Agent Instructions — spec-sync

> **Documentation site:** The project documentation lives at `site/` (Astro + MDX). Run `cd site && bun install && bun run build` to build locally. Content is in `site/src/content/docs/`. Do **not** modify `docs/src/` — that mdBook tree has been removed.

This project uses **spec-sync** to keep module specs (`*.spec.md`) aligned with source code.
Enforcement is **strict** — CI and pre-commit hooks will block on any spec violation.

## Quick Reference

| Command | Purpose |
|---------|---------|
| `specsync check --strict` | Validate specs against code — fix stale, phantom, or missing entries |
| `specsync check --fix` | Auto-add undocumented exports to spec Public API tables |
| `specsync coverage` | Find modules with no spec coverage |
| `specsync generate` | Deterministically create specs for uncovered modules |
| `specsync score` | Score spec quality — target ≥ 80 per spec |
| `specsync new <name>` | Quick-create a minimal spec with auto-detected source files |
| `specsync scaffold <name>` | Full scaffold: spec + companions + registry entry + source detection |
| `specsync add-spec <name>` | Scaffold a spec with companion files (tasks.md, context.md) |
| `specsync hooks install` | Install git pre-commit hooks and IDE agent snippets |
| `specsync agents install` | Install the spec-sync skill for Claude Code, Cursor, Codex, and Gemini CLI, plus the `/specsync:create-spec`, `create-change`, `check`, and `audit` commands for Claude Code, Cursor, and Gemini CLI (Codex receives the skill only) |
| `specsync resolve --remote` | Resolve cross-project spec references |
| `specsync diff --base <ref>` | Show export changes since a git ref (useful for CI/PR reviews) |
| `specsync report` | Per-module coverage report with stale/incomplete detection |
| `specsync comment --pr N` | Post spec-check summary as a PR comment |
| `specsync changelog <range>` | Generate changelog of spec changes between git refs |
| `specsync deps` | Validate cross-module dependency graph (`--mermaid`, `--dot`) |
| `specsync compact` | Compact changelog tables by summarizing old entries |
| `specsync archive-tasks` | Move completed task items to archive section |
| `specsync merge` | Auto-resolve git merge conflicts in spec files |
| `specsync change new <desc>` | Create a draft SDD change with the deterministic interview |
| `specsync change approve/check/finalize <id>` | Drive the single workflow: one scope approval, targeted verification, scoped PR review, and same-PR finalization |
| `specsync change approve <id> --dry-run` | Say whether the approval would be accepted, and why not: the first problem from each of the approval's own checks, with nothing written (`--json` for tools) |
| `specsync change status [id]` | Show current gates and exactly one explicit next action |
| `specsync change ship-status [id]` | Ship readiness: tip class, stages, live GitHub check-run trust when `GITHUB_TOKEN` is set (else local guidance), blockers, multi-active ordering warnings; exits 1 while it names a blocker |
| `specsync change ship [id]` | Preflight ship readiness and finalize when ready (`--dry-run`; after finalize `--push` / `--wait` for archive tip + check-run wait) |
| `specsync change reopen <id>` | Re-verify stale accepted evidence (audited, append-only) |
| `specsync history <module>` | Print a module's Change Log: its frozen table, then one row per `specs/<module>/history/<change-id>.md` fragment that `change check` wrote |
| `specsync doctor` | List every problem in the change records with its fix; `--fix` applies the safe ones, `--dry-run` shows them, and `--close-late <id>|all --actor --reason` closes a merged but never-archived change late, recorded as never re-checked |
| `specsync change correct-owner <id>` | Append audited exact owner corrections (single `--path/--spec`, or batch: repeated flags, `--manifest`, `--all-missing`) |
| `specsync change finalize <id>` | Validate current review/evidence and move the package into the dated archive in the same PR; GitHub performs the merge |
| `specsync change check [id]` | Scoped verification for one change (materialize + spec↔code sync); not archive history |
| `specsync change check [id] --commit` | Verify and commit the materialize → verify sequence CI accepts. Stages tracked edits and the change's own files only; `git add` new source files first |
| `specsync change audit` | Project health over active workspaces and living specs (archives are history) |
| `specsync migrate 5.0` | Backfill 5.0.1-era reopening digest fields idempotently (the remediation `check` prints for missing-field ledgers) |


### Multi-clone / multi-agent change identity

A change is identified by a slug minted from its description. Nothing allocates a `CHG-NNNN` ordinal any more, so two clones can no longer mint the same number by failing to see each other.

- Give each change a **distinct description**. `change new` refuses a slug already in use and names the existing change, its location and its state.
- Two clones that independently choose the *same* description mint the same slug and only meet at merge. Recreate one of them from a distinct description; there is no number to renumber.
- `.specsync/change-sequence.json` carries **historical ordinals only — nothing allocates into it any more**. It is still written, in one direction: `floor_sequence_ledger_to_committed` raises a stale working-tree copy to the committed high-water mark before staging and says so (#533). Do not hand-edit it, and never let a lifecycle commit record it downwards. Restore a damaged one with `git checkout HEAD -- .specsync/change-sequence.json`.
- The historical ordinals it already carries still take part in collision accounting, so an acknowledged historical collision stays acknowledged (see `change status` freeze guidance).


## Shipping a change (happy path)

Do **not** merge a PR while any SDD change is still active. Squash-merge without finalize strands the workspace and orphans verification.

CI is **archive-first**: the `Archive` job runs before everything else, and every other job depends on it. A pushed tip with any open change under `.specsync/changes/` fails `Archive` and runs nothing else, so there is no remote product-tip run to wait for. Verification and review happen locally; CI runs the full lane once, on the archived tip.

```text
1. change approve <id> --actor <human>
2. implement + keep affected_paths / Public API tables current
3. change check <id> --commit          # local evidence on an ancestor of HEAD
   fledge lanes run verify             # CI will not test this tip while the change is open
4. change review <id> --reviewer <human>   # may be the same actor as approve; no CI wait
5. change ship <id>                    # or finalize; do NOT commit between review and ship
6. push the archive commit that ship (or finalize) made, wait for CI (Archive → full lane on that tip), then merge on GitHub
```

If the work used a Chough session, close it out after step 5 and before the push in step 6: commit its story and journal post, run `chough doctor --fix`, and commit the removed folder. Don't commit these between review and ship: `knowledge/journal/` counts toward the review, so the review would go stale. `Archive` also fails while anything is left under `.chough/sessions/`.

Pushing an unarchived tip is fine as a backup, but CI stops at `Archive`. If the full lane fails after archival, push a fix commit on top and keep specs in sync (`specsync check --strict`); a fix that changes the approved scope needs a new change.

Use `change ship-status <id>` any time you are unsure which tip stage you are on.

### Four ordering rules (violations cost a full re-verify cycle)

1. **Review + ship are one step** — recording review binds a workspace digest; committing before finalize stales the review. Ship with the tree still dirty after review.
2. **Finalize one change at a time** — archiving writes under `.specsync/archive/`, which immediately stales every other active change. Sequential only.
3. **Do not batch reviews** — review A then review B before committing invalidates A.
4. **Never merge with active changes** — merge only after every change on the PR is archived. If you merge first, run `change status <id>` on `main`, then `change audit`, and follow the exact state-specific recovery it reports. Do not assume every workflow-v2 record can start with `change check --commit`: an `Accepted` record resumes through `change finalize` or `change ship`, while a `Verifying` record may need a fresh check before review and ship. If history is unavailable, re-record the review anchor before treating the change as current. Workflow-v1 recovery uses the explicit `verify` → `accept` → merge → archive sequence. A green audit does not replace the missing lifecycle steps.


## Before pushing (MANDATORY — keep it FAST)

**Never `git push` without a green pre-push gate.** The CI failures that look "obvious" (fmt, undocumented exports, coverage) are exactly what this gate catches locally.

```bash
fledge lanes run pre-push
# or: ./scripts/pre-push-gate.sh
```

**Target: seconds to ~2 minutes on a warm tree.** This is intentionally *not* a full test suite.

| Step | What | Why fast |
|------|------|----------|
| 1 | `cargo fmt --check` | seconds |
| 2 | `cargo check` | incremental types only (no clippy, no tests) |
| 3 | `specsync check --strict --require-coverage 100 --force` | uses `target/release/specsync` when present |

**Do not** put these in pre-push (they belong in `fledge lanes run verify` / CI):

- full `cargo test` / `change check` verification suite
- `cargo clippy -D warnings` (run in verify)
- docs site / vscode package builds

If step 3 fails with undocumented exports or coverage:

1. Document any new public exports in the module spec Public API table
2. Add or expand a spec `files:` list so `--require-coverage` is met
3. Re-run `fledge lanes run pre-push`

SDD (`specsync change`) is optional. `specsync check` does not require an active change.

When the PR is merge-ready (not every push):

```bash
fledge lanes run verify   # clippy + full test + release build + spec-check
```

Do **not** rely on remote CI as the first formatter or path-coverage check.


## Spec Lifecycle

Specs follow a lifecycle from creation through archival:

1. **Requirements** — Create `requirements.md` in the spec directory. These are high-level acceptance criteria and user stories. They are permanent invariants, not tasks.
2. **Spec creation** — Run `specsync scaffold <name>` or `specsync new <name>` to create the spec, companion files, and detect source files. Complete the spec before writing code.
3. **Active development** — The spec (`*.spec.md`) is the detailed contract. Keep it in sync with code changes. Use `tasks.md` for work items, `context.md` for architectural decisions.
4. **Working specs** — Specs with `status: draft` are in-progress. Promote to `status: stable` once the module's API is settled.
5. **Maintenance** — Run `specsync check --strict` to catch drift. Changes add history fragments, not Change Log rows, so a Change Log table no longer grows; `specsync compact` shortens one an older SpecSync wrote.
6. **Archival** — When a module is deprecated, set `status: deprecated`. Use `specsync archive-tasks` to clean up completed work items.

## Companion Files

Each spec in `specs/<module>/` has companion files — read them before working, update them after:

- **`tasks.md`** — Work items for this module. Check off tasks (`- [x]`) as you complete them. Add new tasks if you discover work needed.
- **`requirements.md`** — Acceptance criteria and user stories. These are permanent invariants, not tasks — do not check them off. Update if requirements change.
- **`context.md`** — Architectural decisions, key files, and current status. Update when you make design decisions or change what's in progress. When `specs/<module>/<module>.3md` exists, that file is the lesson source instead: the first plane is context and later planes are lessons. Record a new lesson on a later plane. `context.md` stays, and it is not what the next change is shown while the 3md file parses.

## Workflow

### Before modifying any module

1. Read the relevant spec in `specs/<module>/<module>.spec.md`
2. Read companion files: `tasks.md`, `requirements.md`, and `context.md`
3. Understand the existing API contract before making changes

### After making changes

1. Update the spec's Public API table if exports changed
2. Do not bump `version:` or add a Change Log row: `change check` records the change in `specs/<module>/history/<change-id>.md`, and `specsync history <module>` shows the whole log
3. Leave the existing Change Log table as it is; it is frozen
4. Mark completed items in `tasks.md`, add new ones discovered
5. If `<module>.3md` exists, add the lesson on a later plane of that file. Otherwise update `context.md` with decisions made and current status
6. If requirements changed, update `requirements.md`
7. Run `specsync check --strict` and fix all errors

### Before creating a PR

1. Run `specsync check --strict` — all specs must pass with zero warnings
2. Run `specsync score` and improve any spec scoring below 80
3. CI will **fail** if specs are out of sync (enforcement is strict)

## Spec Format

Each `*.spec.md` needs YAML frontmatter (`module`, `version`, `status`, `files`) and sections: Purpose, Public API, Invariants, Behavioral Examples, Error Cases, Dependencies, Change Log (the default `required_sections`). Requirements live in `requirements.md` beside the spec. Public API tables must use backtick-quoted names matching actual code exports.

## MCP Integration

For richer integration, run `specsync mcp` to start the MCP server. By default it is read-only and exposes `specsync_check`, `specsync_coverage`, `specsync_score`, `specsync_issues`, and `specsync_list_specs`; `specsync mcp --allow-write` adds the mutating `specsync_generate` and `specsync_init` tools.

## CI vs Trust (approximately 95% confidence, no duplicate suites)

See **[docs/ci-confidence.md](docs/ci-confidence.md)**.

| Gate | Authority |
|------|-----------|
| Product tests, clippy, coverage, audit, site, vscode | **GitHub CI** |
| PR release binary + contract on that binary + Augur + Attest | **Trust workflow** |
| Full local suite before "done" | `fledge lanes run verify` |
| Trust GitHub lifecycle | `trust-lifecycle` (types only — CI already tested) |

Do **not** reintroduce `cargo test` into the Trust GitHub lifecycle lane.
CI runs the product lane (tests, clippy, coverage) on Ubuntu only. macOS runs in the immutable
release-candidate lane (`.github/workflows/release.yml`, Tier B); Windows is neither built nor
published as of 6.0 (#735).

<!-- CorvidLabs trust toolchain: BEGIN (managed, do not edit inside) -->
## CorvidLabs trust toolchain

This repository uses one trust gate. Every session must use it and must not bypass or weaken it.

- Run `fledge trust verify` before calling a change complete.
- Keep module specs synchronized with implementation changes.
- Treat an Augur block verdict as a hard stop that must be surfaced and de-risked.
- Record and verify provenance with Attest after the repository's verification lane passes.
- Keep generated trust configuration and this managed block in place.

<!-- CorvidLabs trust toolchain: END -->


## Human intent

This repository should use [hi (Human Intent)](https://corvidlabs.xyz/hi): plain
sentences saying what people want, each with a permanent id, kept in `hi/`.
Tickets and specs are generated from them.

If there is no `hi/` here yet, start one from real work rather than from the code:

1. When I ask for a feature, draft its criteria first — one plain sentence each,
   about what somebody **wants**, not what the code does. Private test: you should
   be able to put *As a ___,* in front of it. Leave those words out of the file.
2. Show them to me and stop. Capture nothing I have not agreed to.
3. Capture what I confirm, one per command: `hi SEND-1 "the sentence, in my words"`.
   You pick the id. Letters are cases and numbers are steps (`SEND-1.a.1`), and an
   id is permanent and never reused, so choose like you will say it out loud.
4. Then build. `hi check` fails only on a structurally broken file, never on
   unfinished intent.

Do this before every feature, not only the first one. Do **not** bulk-generate
criteria from the code or from existing tickets: a hundred plausible sentences
nobody said is worse than five real ones, and an id spent on a wrong sentence is
spent forever.

Install: `brew install corvidlabs/tap/hi`, or `cargo install human-intent`.
