---
spec: cli_args.spec.md
---

## User Stories

- As a user, I want one consistent Clap grammar and global flags.
- As a developer, I want deterministic generation arguments without credential-bearing inference choices.
- As an agent user, I want native Agents, MCP, Lifecycle, and Change command surfaces preserved.
- As an MCP operator, I want mutation to require an explicit command-line capability grant.

### REQ-cli-args-001

The `cli_args` module SHALL preserve truthful user-visible behavior for the pre-6.0 product fixes landed in this change.

Acceptance Criteria
- Related tests remain green.
- No intentional regression of SpecSync 6.0 lifecycle verbs.

### REQ-cli-args-002

The shared CLI grammar SHALL expose deterministic generation without embedded inference selection.

Acceptance Criteria
- `generate` retains deterministic module, uncovered, and batch selection.
- `generate` exposes no provider or model flags.
- Agent installation and MCP commands remain available.

### REQ-cli-args-003

The shared CLI grammar SHALL describe the files produced by initialization and full spec scaffolding accurately.

Acceptance Criteria
- `init` help names `.specsync/config.toml` rather than the retired root JSON configuration.
- Global option help names the canonical configuration and every accepted output format.
- `add-spec` help describes the required companion set and optional design artifact.
- `new --full` help lists the required companion files and identifies `design.md` as optional.
- Help-only corrections do not change argument parsing or command behavior.

### REQ-cli-args-004

The shared CLI grammar SHALL expose a complete explicit command for supported accepted interview
metadata correction.

Acceptance Criteria

- `change correct` requires a change ID, supported field, `yes` or `no` value, human actor, and
  non-empty reason input.
- Help distinguishes accepted metadata correction from delivery-only `change reopen`.
- Missing audit arguments and invalid field/value choices fail through deterministic Clap errors.

### REQ-cli-args-005

The shared CLI grammar SHALL expose one explicit audited command for correcting an exact canonical
owner used by reopened acceptance evidence.

Acceptance Criteria

- `change correct-owner` requires a change ID, exact portable path, canonical spec module, human
  actor, and non-empty reason.
- The canonical module is provided through `--spec` and remains distinct from semantic rescoping.
- Missing path, module, actor, or reason inputs fail through deterministic Clap errors before any
  domain mutation.

### REQ-cli-args-006

The shared CLI grammar SHALL expose batch selection for `change correct-owner` while keeping actor
and reason mandatory and rejecting empty or conflicting selection modes before domain mutation.

Acceptance Criteria

- `--path` and `--spec` are repeatable; one `--spec` may apply to every path, or path/spec counts must match.
- `--manifest` accepts a JSON array of path/module objects or TSV `path<TAB>module` lines.
- `--all-missing` requires exactly one `--spec` and excludes `--path`/`--manifest`.
- Actor and reason remain required.
- Empty or conflicting selection fails through deterministic Clap errors before domain mutation.

### REQ-cli-args-007

The shared CLI grammar SHALL expose the 5.0 ledger migration as an optional source-family
positional on the `migrate` command.

Acceptance Criteria

- `specsync migrate 5.0` selects the ledger backfill mode; bare `specsync migrate` keeps the
  v3→v4 default.
- An unknown source family fails through a deterministic Clap validation error before any
  mutation.
- `--dry-run` and `--no-backup` remain accepted in both modes.

### REQ-cli-args-008

The shared CLI grammar SHALL expose explicit MCP write authorization.

Acceptance Criteria

- `specsync mcp --allow-write` enables mutating MCP tools.
- Omitting the flag keeps MCP read-only.
- Help describes the configured-root security boundary.

### REQ-cli-args-009

The shared CLI grammar SHALL expose the single discoverable change workflow without a SpecSync
merge command or lifecycle-mode selection.

Acceptance Criteria

- `change new`, `change approve`, `change check`, `change status`, and `change finalize` use plain
  names and help text matching the documented path.
- Existing global `--strict` selects additional validators on the same commands and evidence; it
  does not select another lifecycle.
- No lifecycle-mode, second-approval, closing-approval, `finalize-merge`, or SpecSync `merge`
  grammar is added.
- `change finalize <id>` prepares and archives the current PR change but has no GitHub merge input.
- `change review <id> --reviewer <identity>` accepts a stable ASCII reviewer claim and defaults to
  `pass`; `--verdict pass|block` records an explicit conclusion without adding another lifecycle
  mode or approval.
- Existing historical repair commands remain available without appearing in the newcomer core path.
- Existing change grammar remains compatible.

### REQ-cli-args-010

The CLI argument surface for `change check` SHALL accept `--commit` and `--push`.
`--push` requires `--commit`.

Acceptance Criteria

- Parsing `change check --commit --push` sets both flags.
- Parsing bare `change check` leaves both flags false.
- Help text exposes both flags.

### REQ-cli-args-011

The CLI SHALL expose `change ship-status [ID]` and `change ship [ID]` as
first-class `ChangeAction`s.

Acceptance Criteria

- Both subcommands are listed in `change --help`.
- `ship-status --help` mentions tip class, trust guidance, archive, and finalize.
- `ship --help` describes preflight and finalize-when-ready behavior.
- With no ID, `ship-status` reports every active change; `ship` requires a change
  id or a unique active change.

### REQ-cli-args-012

`change finalize --help` SHALL mention that finalization writes an archive tip
intended for the same pull request, and that merging before finalize orphans
verification evidence.

Acceptance Criteria

- Help text for `change finalize` references the archive tip and same-PR merge
  order (merge only after finalize).

### REQ-cli-args-013

The change ship CLI SHALL expose optional multi-tip orchestration flags without
changing the default finalize-only behavior.

Acceptance Criteria

- `change ship` accepts `--push`, `--wait`, and `--wait-timeout-secs` (default 900).
- `--dry-run` remains available and is mutually exclusive with `--push` and `--wait`.
- Help text names the flags; default ship without flags still only finalizes when ready.

### REQ-cli-args-014

The strict-score flag SHALL document its inclusive boundary and the directory consequence at the point of use.

Acceptance Criteria
- The help text states that omitting an explicit floor implies eighty and that eighty passes.
- It states that a `files:` entry naming a directory scores zero and therefore fails the floor, so a reader learns the interaction without reading the scoring module.

### REQ-cli-args-015

The CLI help SHALL describe scoped review as a recorded human review with a stable reviewer claim, without claiming that local review recording or finalization authenticates the reviewer identity or retrieves an authenticated GitHub verdict.

Acceptance Criteria
- Reviewer help distinguishes a recorded claim from authentication enforced by separately configured hosted policy.
- The scope approver may perform the scoped human review.
- Argument grammar, pass/block behavior, and required review/freshness gates remain unchanged.

### REQ-cli-args-016

The `--enforcement` help summary SHALL name `strict` as the default mode, consistent with the accepted-value descriptions and the 6.0 default.

Acceptance Criteria
- `specsync check --help` describes `--enforcement` as strict by default, with `enforce-new` and `warn` as the opt-in alternatives.
- Argument grammar, accepted values, and runtime enforcement behaviour are unchanged.

### REQ-cli-args-017

`specsync check` SHALL accept a repeatable `--spec NAME` flag whose matching is identical to the positional SPEC argument. `change check` records this form as `specsync check --spec <name>`.

Acceptance Criteria
- `specsync check --spec auth --spec billing` parses as a Check command whose `spec` vector is `["auth", "billing"]`.
- Combining `--spec` with positional SPEC validates the union.
- Omitting both still validates every spec.

### REQ-cli-args-018

The `mcp` command SHALL accept optional `lock` and `diff` subcommands via `McpAction` while preserving bare `specsync mcp` as the stdio server entrypoint.

Acceptance Criteria

- `specsync mcp` / `specsync mcp --allow-write` still start the MCP server (`action: None`).
- `specsync mcp lock` / `specsync mcp lock --write` parse as `McpAction::Lock`.
- `specsync mcp diff` parses as `McpAction::Diff`.
- Help lists the lock/diff subcommands under `mcp`.

### REQ-cli-args-019

The CLI SHALL accept `specsync change pr` as the command that archives a ready change, pushes the branch, and prepares the pull request. The command SHALL NOT merge the pull request.

Acceptance Criteria
- `specsync change pr` parses as a change subcommand.
- The command takes an optional change id.
- Parsing it does not imply a merge.

### REQ-cli-args-020

The CLI SHALL parse `change reconcile-history ID --actor ACTOR --reason REASON` as an explicit historical scope request, requiring both actor and reason, without implying approval or merge.

#### Acceptance Criteria

- Help lists reconcile-history under change.
- Missing actor or reason fails argument parsing. Existing command grammar remains unchanged.

### REQ-cli-args-021

The CLI SHALL parse `change send-back ID --actor ACTOR --reason REASON`, requiring both actor and reason.

#### Acceptance Criteria

- Help lists send-back under change.
- Missing actor or reason fails argument parsing. Existing command grammar remains unchanged.

### REQ-cli-args-022

The CLI SHALL parse `change audit --archives` as an opt-in request to also re-validate every archived change's own workflow-version history. The global `--strict` flag does not select it.

#### Acceptance Criteria

- Help lists `--archives` under `change audit`.
- `change audit` without `--archives` parses exactly as before, with or without `--strict`.

### REQ-cli-args-023

The CLI SHALL parse `merge --install` and `merge-file` with the ancestor, current, and other paths.

Acceptance Criteria
- `merge --install` is a flag on the `merge` command.
- `merge-file` takes the ancestor path, the current path, the other path, and an optional pathname.
- Existing global flags still parse around both commands.

### REQ-cli-args-024

The `change status`, `change show`, `change list` and `change ship-status` subcommands SHALL accept an optional `--timeout <secs>` argument taking a whole number of seconds; a value that is not a non-negative integer SHALL be refused by argument parsing.

Acceptance Criteria
- `specsync change status --timeout 30` parses; `--timeout -1` and `--timeout abc` are refused.

### REQ-cli-args-relayed-decision-001

The `change approve` and `change review` grammar SHALL accept optional `--words`, `--where` and `--recorded-by` strings, and the `--actor` and `--reviewer` help SHALL say that the name is a recorded claim, not authenticated identity.

#### Acceptance Criteria

- `change approve <id> --actor <name> --words <text> --where <text> --recorded-by <agent>` and the same three flags on `change review <id> --reviewer <name>` parse into the change action.
- `change approve` and `change review` without the three flags parse exactly as before.

### REQ-cli-args-025

The `doctor` subcommand SHALL accept `--fix`, `--dry-run`, a repeatable `--close-late <id|all>`, `--actor <name>` and `--reason <text>`, together with the global output flags; argument parsing SHALL refuse `--close-late` given without `--fix`, `--actor` and `--reason`, and `--dry-run` given without `--fix`.

Acceptance Criteria
- `specsync doctor`, `specsync doctor --fix`, `specsync doctor --fix --dry-run` and `specsync doctor --fix --close-late a --close-late b --actor X --reason Y` parse.
- `specsync doctor --close-late a --actor X --reason Y` (no `--fix`), `specsync doctor --fix --close-late a` (no actor or reason) and `specsync doctor --dry-run` are refused by argument parsing.

### REQ-cli-args-relay-repair-001

The CLI SHALL parse `change repair-relays <id>` into the change action, taking the change id and no other arguments.

#### Acceptance Criteria

- Help lists `repair-relays` under `change`.
- `change repair-relays` without an id fails argument parsing, and existing change grammar parses exactly as before.

### REQ-cli-args-recovery-retirement-001

The CLI SHALL parse change retire with an id and required actor, reason, replacement and authority-source arguments.

Acceptance Criteria
- Missing required arguments refuse before mutation; existing change command grammar remains unchanged.


- Optional --source-kind accepts accepted-receipt (default) or committed-audited-reopening-unproven; unknown values refuse before mutation.

### REQ-cli-args-026

The `history` subcommand SHALL take one required positional `<module>`, together with the global output flags.

Acceptance Criteria
- `specsync history auth` and `specsync --format json history auth` parse; `specsync history` with no module is refused by argument parsing.

### REQ-cli-args-027

The `change approve` subcommand SHALL accept `--dry-run` together with its existing flags and the global output flags.

Acceptance Criteria
- `specsync change approve <id> --dry-run` and `specsync --json change approve <id> --dry-run --actor Ada` parse; `specsync change approve <id>` still parses, with the dry run off.

### REQ-cli-args-028

The CLI argument surface for `change check` SHALL accept `--allow-loss <digest>`. A bare `change check` SHALL leave it unset. The flag SHALL combine with `--commit` and `--push`. Help text SHALL expose it.

#### Acceptance Criteria

- Parsing `change check <id> --allow-loss` with a digest sets that value.
- Parsing bare `change check` leaves the value unset.
- Help text names `--allow-loss`.

