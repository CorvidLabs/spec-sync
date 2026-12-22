---
spec: cmd_change.spec.md
---

# Requirements

### REQ-cmd-change-001

The system SHALL provide equivalent text and JSON interfaces for the complete SDD lifecycle and its explicit semantic-succession adoption.

Acceptance Criteria
- Humans receive concise next-action guidance and one consistent accepted-validity reason.
- Agents receive stable records, summaries, question identifiers, manifests, supersedes edges, and successor evidence.
- `change supersede` records explicit predecessor/path/module/digest obligations only before definition approval.
- `change approve --portable-5-0-1` records one atomic marked pair and renders it as one definition transition.
- Audited reopen returns the verifying change and its versioned supersession event in deterministic JSON.
- Active accepted check/status/reopen/archive eligibility render exact, successor-covered, provisionally-covered, or stale; archived status renders authenticated-history or corrupt-history.

### REQ-cmd-change-002

The change command adapter SHALL render accepted metadata correction and its complete effective audit
view equivalently in text and deterministic JSON.

Acceptance Criteria

- Correct JSON is the typed domain result containing original/effective values, ordered history,
  actor, reason, timestamp, digests, added artifacts, prior evidence, gate health, and next action.
- Human output names the field transition, newly required artifacts, and next required gate.
- Show and status expose corrected effective values and history rather than silently reporting the
  original answer as current.
- Domain failures exit non-zero and emit no success output.

### REQ-cmd-change-003

The change command adapter SHALL expose audited exact acceptance-owner correction equivalently in
text and deterministic JSON.

Acceptance Criteria

- `change correct-owner` delegates all ownership policy to the change domain module.
- JSON emits the persisted corrected change record, including its append-only owner correction.
- Human output names the exact path, canonical module, actor, and next definition-approval gate.
- Domain rejection exits non-zero without success output or partial lifecycle mutation.

### REQ-cmd-change-004

The change command adapter SHALL resolve batch correct-owner selection, delegate policy to the
change domain, and render text/JSON results without partial lifecycle mutation on failure.

Acceptance Criteria

- `change correct-owner` delegates all ownership and transactionality policy to the change domain.
- JSON emits the persisted corrected change record, including every appended owner correction.
- Human output names the number of corrections appended (or the single path/module for one entry)
  and the next definition-approval gate.
- Domain rejection exits non-zero without success output or partial lifecycle mutation.

### REQ-cmd-change-005

The change command adapter SHALL guide every user through the single one-approval workflow and
same-PR finalization without performing an external merge.

Acceptance Criteria

- `status` always prints exactly one explicit next action.
- `status`, `show`, a passing `check`, `approve`, `review`, `finalize`, and ship's finalize each end
  with exactly one `Handoff:` line (after `Next:` where one is printed) — `safe`, `conditional`, or
  `not yet`, the domain's reason, and `Before clearing:` steps when it is not safe. JSON carries the
  same decision under `summary.handoff` wherever a summary is rendered and under `handoff` on the
  approve transition. The adapter renders the domain's verdict and never computes its own.
- When scope approval is missing or stale, status prints the exact current digest next to that
  approval action.
- Status requests renewed approval for a material stable-scope change and lists each added or
  removed criterion, affected spec/path, dependency, supersession obligation, or changed intent in
  plain language, and for a semantic delta body edited after the approval that recorded it, naming
  each such module; other execution/evidence-only changes direct the user to `change check` instead.
- Newcomer output teaches `new → approve → implement → check → review → finalize → GitHub merge`.
- Agent-authored status identifies a missing scoped review and explains that opening or updating the
  PR requests the configured review check.
- Status names any strict validators required by `--strict`, project policy, or release/security
  classification without presenting a different lifecycle.
- `finalize` reports the implementation parent, archived path, finalization digest, and readiness
  for GitHub merge; it never claims to merge or invokes a provider merge API.
- JSON and text expose the same current gate and next action; text status names re-approval for
  every approved, implementing, or verifying change whose approval is not current.
- Review output exposes the persisted `pass` or `block` verdict; domain rejection of a scope
  approver acting as reviewer exits non-zero without success output.
- Review identities are stable ASCII claims, attempts are append-only, and output does not imply
  authentication before the required GitHub check is proven.

### REQ-cmd-change-check-scoped-001

`specsync change check` SHALL run scoped verification for one change and SHALL NOT
invoke full archive terminal-evidence revalidation.

When `--commit` is set, after a successful first verification the command SHALL
commit any materialized working-tree changes, re-run scoped verification against
the committed tip, and commit the resulting verification evidence. A failed first
verification SHALL leave the git history unchanged.

When `--push` is set without `--commit`, the command SHALL fail before running
verification. When both are set, a successful commit sequence SHALL end with
`git push`.

Acceptance Criteria

- `change check --commit` leaves recorded verification evidence that
  `change audit --archives` accepts for that change when the tree is otherwise clean.
- A failing first verification produces no new commits.
- `--push` without `--commit` fails with an error naming the requirement.

### REQ-cmd-change-audit-001

`specsync change audit` SHALL report active-workspace and living-spec integrity and exit non-zero when the report contains errors.

Acceptance Criteria
- Output does not dump authenticated-history lines for archived changes.
- Checked count reflects active changes in scope.

### REQ-cmd-change-006

The change command adapter SHALL render draft next-action guidance that prefers completing incomplete selected artifacts over recommending definition approval, using lightweight artifact completeness without digest-bearing loaders for text mode.

Acceptance Criteria

- Text and JSON next-action guidance do not recommend change approve for interview-complete drafts with incomplete selected artifacts.
- Completeness guidance remains available without writing digests into cleartext text sinks.

### REQ-cmd-change-007

`specsync change ship-status` SHALL report ship readiness for an active change,
including local tip classification and optional live GitHub check-run trust:

- HEAD tip class: `product`, `review_only`, `archive_only`, or `other`
- verification tip presence and ancestry relative to HEAD
- whether a scoped review is recorded, and whether the recorded review is still current
- archive-first trust guidance: verify and review locally, ship, then push the archive tip;
  CI runs the full lane only on a tip whose changes are all archived
- when `GITHUB_TOKEN` is set and the git remote is GitHub, live check-run trust for the
  HEAD commit SHA (falling back to the parent) with `trust.status` in
  `green` | `pending` | `failed` | `empty` | `unavailable` and
  `trust.source` = `github_check_runs`
- when the token is absent, lookup fails, or `SPECSYNC_SHIP_LOCAL_GUIDANCE` is set,
  `trust.status` is `local_guidance` or `unavailable` and the command still succeeds
- ordered ship stages with concrete next actions
- blockers, warnings (including merge-before-finalize), and `ship_next`
- sibling active change ids and multi-active ordering warnings when present

Acceptance Criteria

- JSON includes `tip_class`, `tip_sha`, `parent_sha`, `trust`, `stages`,
  `verification_present`, `verification_ancestor_of_head`, `review_present`,
  `review_currency`, `ready_to_finalize`, `blockers`, `warnings`, `sibling_active_ids`,
  and `ship_next`.
- `review_currency` is `missing`, `unreadable`, `current`, `stale`, or `unavailable`, and
  `ready_to_finalize` is true only when it is `current`. Existence of `review.json` is not
  currency: finalization additionally requires the recorded review to still match the tree, so
  readiness that asked only whether the file existed recommended the very verb that then refused.
- A recorded review that is decidably out of date is a blocker naming what moved and the
  re-review that repairs it, and the review stage reports `current` rather than `done` so the
  named next action is the recovery instead of the refused verb.
- A recorded review whose currency could not be determined is reported as `unavailable` and is
  never reported as satisfied. It produces a warning stating that currency could not be
  determined and naming the re-review that re-anchors it, rather than a blocker, because whether
  an unobtainable guarantee ought to block is not a question this command settles.
- `ship-status` and `finalize` reach the same conclusion about the same change on the same tree:
  ship-status never reports a change ready that finalization will refuse on review currency.
- Tip class is derived from the paths changed in HEAD relative to its first parent
  (or working-tree vs HEAD when HEAD is not a useful tip).
- An absent or non-ancestor verification commit is a blocker naming re-check.
- A non-archived change always warns not to merge while the change is still active.
- When other active changes exist, warnings name finalize-one-at-a-time, do-not-batch-reviews,
  and do-not-merge-with-active-changes rules.
- Live trust queries never fail the ship-status command; errors appear under `trust.error`
  with `trust.status` = `unavailable`.
- Offline and no-token runs keep `trust.status` = `local_guidance` without network access.
- No trust guidance or stage action tells the operator to push a product tip and wait for
  remote CI before review, or to push a review/archive tip that reuses a parent's trust. A
  failed Archive check on a tip with an open change is described as expected, with ship and an
  archive-tip push as the next step.
- Stage ids stay `product_tip`, `review_tip`, `archive_tip` and `merge`; only their titles and
  actions describe the archive-first flow.

### REQ-cmd-change-008

`specsync change ship [ID]` SHALL run ship preflight for one change and, when
`ready_to_finalize` is true, perform finalize. When not ready it SHALL exit
non-zero and print blockers and the next stage without mutating state.
Ship preflight, including `--dry-run`, SHALL run the canonical-ownership check
finalize runs over the change's delivery inputs. A production-source input that
no declared module owns SHALL be a blocker naming the path, the module that owns
it, and the recovery (`specsync change send-back <id>`, then
`specsync change answer <id> affected_specs <modules>`); `change ship-status`
SHALL report the same blocker and SHALL NOT report the change ready to finalize
(#986, #956). An unowned input the change has not modified SHALL instead be named with a
narrowing recovery
(`specsync change send-back <id>`, then
`specsync change answer <id> affected_paths <paths>` listing every file the
change adds, edits or deletes inside its current scope, or a quoted
`'<path>,<path>'` placeholder when no such list can be written as that answer), because declaring its owner would pull an untouched module into the
change (#1000). An input counts as modified by the change when it differs from the
merge base with the remote default branch (the base the coverage gate diffs
against locally) or is untracked, and no other active change covers it: an upstream edit
merged into the branch is not the change's work, and a path another active change
covers is left to that change. Without a full commit id as the change's base
commit, a merge base with the remote default branch, a readable set of active
changes, or a complete spec listing, every input keeps the declare recovery,
as it does once the change's own commits have reached the remote default branch
(HEAD is that merge base although the change has commits past its base, or the
merge base already holds the change's own workspace). When both kinds are
present, one send-back carries both answers. An untouched input whose owners the
declare answer already declares is not narrowed.

Optional orchestration flags after a successful finalize (or for already-archived
changes):

- `--push` SHALL commit the archive tip when the working tree is dirty and run
  `git push` for the current branch.
- `--wait` SHALL poll GitHub check-runs for HEAD (using the same in-process REST
  path as ship-status trust) until overall status is `green`, `failed`, timeout,
  or offline/`GITHUB_TOKEN` absent (reported as `local_guidance` without failing
  when no token).
- `--wait-timeout-secs` SHALL bound the wait (default 900).
- `--dry-run` SHALL refuse combination with `--push` or `--wait`.

Acceptance Criteria

- Exit code 0 only when preflight is clean and finalize succeeds (or the change
  is already archived and nothing remains), and optional push/wait succeed.
- Exit code non-zero when blockers remain, push fails, wait sees failed checks,
  or wait times out.
- Text and JSON outputs name the current tip class and next ship stage; JSON may
  include `push` and `wait` result objects when those flags are used.
- When sibling active changes remain after finalize, next guidance names them and
  requires their own check → review → ship cycle before merge.
- A no-spec-change change whose directory scope delivers production source a
  module owns is not ready: `change ship-status` names the blocker and the
  recovery, `change ship --dry-run` exits non-zero, and running the named
  recovery ships it (#986, #956).
- When a directory scope covers an unowned file the change never modified, the
  recovery names that file and says to narrow `affected_paths`; a modified
  unowned file in the same scope keeps the declare-the-owner recovery (#1000).

### REQ-cmd-change-009

Text `specsync change show`, `specsync change status <id>`, and aggregate
`specsync change status` SHALL fail closed before emitting a successful lifecycle projection
when an active change has invalid correction-ledger health.

Acceptance Criteria

- Each affected text command exits non-zero and emits the same safe correction-ledger integrity
  diagnostic.
- No successful identity, answer, next-action, or correction-count output precedes that diagnostic.
- JSON inspection retains its typed fail-closed behavior.
- Valid active changes retain their existing text output and exit status.

### REQ-cmd-change-010

Lifecycle commands that mutate an existing change and then render its record SHALL validate
correction-ledger integrity before persistence and render from that validated transaction result.

Acceptance Criteria

- `answer`, `depend`, and `supersede` reject an invalid existing correction ledger before
  changing lifecycle files.
- A ledger that becomes invalid while a mutation waits for the project lock is rejected after lock
  acquisition and before persistence.
- Successful mutation output uses the effective definition, correction history, and selected
  normal/strict summary returned by the domain transaction, so a later ledger change cannot
  produce a nonzero exit or contradictory JSON after persistence.
- Read-only text show, status, and list views retain their existing fail-closed behavior.
- Valid mutation and rendering behavior is unchanged.
- The `cmd_change` canonical contract version is incremented.

### REQ-cmd-change-011

Commands that enumerate active changes SHALL distinguish an empty project from a project whose workspaces could not be read, and SHALL never present a partial roster as a complete one.

Acceptance Criteria
- `list` and `status` print every readable change, then name each unreadable workspace with the reason including the offending path, and exit non-zero.
- The empty-project line is printed only when enumeration succeeded and found nothing, so a project whose only workspace is unreadable never reports itself as empty.
- `ship-status` reports the same roster and the same non-zero exit for the same tree, and its JSON carries the unreadable entries alongside the readable ones.
- JSON output is a single parseable document in both cases: the historical bare array while every workspace is readable, and an object carrying `changes` and `unreadable` once any workspace is not.
- `ship` and lifecycle commit resolution refuse to infer a target change while any workspace is unreadable, rather than selecting from the readable remainder.
- Sibling-active-change reporting counts unreadable workspaces as active, so an unreadable workspace is never reported as nothing else being in flight.
- A project with no active changes retains its existing empty-project output and zero exit status.

### REQ-cmd-change-012

Lifecycle commits SHALL apply the sequence-ledger floor before staging, and SHALL NOT block the author when they do.

Acceptance Criteria
- Materialize, verification-evidence and archive commits all floor the ledger before staging.
- A change whose ledger went stale while its branch sat still completes, because the author caused nothing and blocking them would punish a race they cannot observe.
- The disclosure appears on standard error rather than standard output, so `--format json` output remains a single parseable document.

### REQ-cmd-change-013

The lifecycle staging path SHALL raise a stale sequence ledger before staging it, and that wiring SHALL be asserted rather than only the function that performs it.

Acceptance Criteria
- A commit produced by the lifecycle staging path over a working tree whose ledger is below the committed mark carries the committed mark, not the stale one.
- Removing the raise from the staging path fails a test, so the connection between the mechanism and its caller cannot be severed while the suite stays green.

### REQ-cmd-change-014

`change ship-status` SHALL name a next action the same binary will accept, and SHALL resolve a change's verification and review evidence from wherever that change currently lives.

Acceptance Criteria
- Outside the shipping window — draft, accepted, and archived — the printed next action equals the lifecycle next action, so a draft is told to answer its interview rather than to commit verification, an archived change whose terminal evidence authenticates is told there is no further action, and an archived change whose terminal evidence is `corrupt-history` is told the restore that recovers it, the same step `change status` names.
- The next action is always a runnable command and never a restatement of a blocker; blockers continue to render on their own lines.
- An archived change reports the verification commit and the scoped review recorded in its archive package, rather than reporting none and missing because the artifacts were sought at the active workspace path it has left.
- Evidence resolution reuses the single active-or-archive workspace resolver rather than introducing a third path-construction idiom.
- An unreadable or unparseable archived verification artifact reports no verification evidence and leaves the command successful, so an already-damaged repository is not made harder to inspect.

### REQ-cmd-change-015

The change CLI SHALL accept a scoped-review `--reviewer` who is the definition approver, and SHALL NOT report an independent-review rejection solely for that reason. Next-action copy SHALL name `--reviewer <human>`. Ship-status, status, and finalize diagnostics SHALL describe a scoped human review and SHALL NOT tell the operator to invent a second identity.

Acceptance Criteria

- `specsync change review --reviewer <approver>` succeeds when other review gates pass.
- Status, ship-status, and finalize diagnostics use `--reviewer <human>` rather than `--reviewer <other>`.
- Next-action and ship-status stage copy name scoped review, not a required second person.
- `docs/ADOPTING.md` examples use `--reviewer "<human>"` and do not instruct adopters to pass `"<someone else>"`.
- A blocking verdict still blocks finalization.

### REQ-cmd-change-016

`change ship-status` SHALL derive product-stage completion from recorded verification content currency, consistently with its readiness calculation, rather than treating commit ancestry as proof of freshness.

Acceptance Criteria
- Current verified content with rewritten ancestry reports the product stage as done.
- Changed verification inputs report the product stage as incomplete even if the recorded commit remains an ancestor.
- Product-stage explanatory text describes content currency truthfully; ancestry remains separately observable diagnostic data.
- Missing or malformed evidence does not become a completed product stage.
- Existing scoped-review currency and finalization gates retain their behavior; this change does not decide #694's unavailable-review policy.

### REQ-cmd-change-017

`change check --commit` and `change ship --push` SHALL commit only the project's tracked edits and the untracked paths the change domain reports the change owns, and SHALL NOT stage any other untracked file.

Acceptance Criteria
- Staging uses explicit literal pathspecs; no lifecycle commit runs `git add -A`.
- An untracked file outside the change's owned paths is absent from the materialize, verification-evidence and archive commits and from what `--push` publishes, and it stays untracked and unmodified in the working tree.
- The change's own untracked workspace, its archive package, the canonical spec files its deltas write, the lifecycle ledgers, and every tracked edit are still committed, so the committed tree is the tree that was verified.
- Each untracked file left out is listed once per run on standard error, bounded for a long list, with guidance to `git add` what belongs to the delivery and to move, delete or ignore the rest; after `check --commit` the guidance also says that removing one stales the recorded verification and names the command that re-records it. Standard output under `--format json` stays a single document.
- Lifecycle runtime files, the project lock and the transaction journal, are neither staged nor listed.
- Unmerged entries are not staged, so an unresolved conflict still stops the commit instead of being recorded as resolved.
- `check --commit` makes no commit unless its first verification passes. When the re-verification against the committed tree fails, the materialize commit stays on the branch, and the error names that commit and the command that resumes.

### REQ-cmd-change-018

`change new`, `change status`, and `change show` SHALL render the open-change briefing in text and in JSON. `change finalize` and `change ship` SHALL name the lesson-bundle path in text and in JSON. Their next action SHALL remain the merge instruction, so merging SHALL NOT wait on copying lessons into the spec.

Acceptance Criteria
- The structured result of new, status, and show includes the same briefing the text result prints.
- Finalize and ship text name the bundle path on a line other than the next action.
- The next action of ship, when the change is ready and no sibling changes remain, is still the merge instruction.
- JSON for finalize and ship keeps `lesson_bundle`.

### REQ-cmd-change-019

The command SHALL make a pull request show whether its change is still open or already archived. An open change SHALL leave the pull request unfinished. When every change is archived, the pull request SHALL say it is ready to merge once the other checks are green. When it is time to archive, `change ship` SHALL archive the change, commit that archive, and say that merging is the step that is left. When it is not time, the same place SHALL say the one reason and the one command. When more than one change is open, the pull request SHALL say which one to archive first.

Acceptance Criteria
- The Archive check fails while a change workspace is open, names the one to archive first, and names one command.
- The Archive check passes only when no change workspace is open, and its message says the pull request is ready to merge when the other checks are green.
- The required CI gate fails while the Archive check fails.
- The Archive check runs before every other CI job. While it fails no other job runs, and both SpecSync implementation ready and the required CI gate fail.
- `change ship` on a ready change commits the archive tip and its next line says to push, wait until the checks are green, and then merge.
- `change ship` on a change that is not ready names one reason and one command and does not say to merge.
- When several changes are open, the one closest to archive is named first. Accepted comes before verifying, and a tie goes to the lowest id.
- A workspace whose state says archived but that still sits in `.specsync/changes/` is still open.
- A directory under `.specsync/changes/` that holds a file or symlink but no `state.json` is still open, and the command is `specsync change status <id>`. That command says to restore state.json or remove the stray directory. A directory with no file or symlink is not an open change.
- `change ship` recommends `change ship` only for a workflow-v2 verifying change whose review verdict is pass and whose reviewed commit is HEAD. A block, a legacy record, or a review of another commit is told to run `change status`.

### REQ-cmd-change-020

The command SHALL archive a ready change, push its branch, and prepare the pull request in one command. An existing pull request for that branch SHALL be left in place. The command SHALL NOT merge the pull request.

Acceptance Criteria
- `specsync change pr` archives a ready change that is still open and is the one to archive first, using the same commit as `change ship`.
- A change that is not ready is not archived. The command still pushes the branch and opens or reuses the pull request, then names the one reason and the one command.
- The command runs `fledge lanes run pre-push` before it pushes. A failed gate does not push.
- After the archive commit, the command pushes the current branch.
- When a pull request for the branch is already open, the command prints that pull request and does not open another.
- A closed or merged pull request is not reused.
- When no pull request is open, the command opens one. When `origin/HEAD` cannot be read, the base branch is left for GitHub to choose.
- When every change is archived, the next line says to wait until the checks are green and then merge. When one is still open, the next line names it and does not say to merge.
- The command prints one JSON document and does not merge.
- Re-running `change ship` on an already archived change commits only that archive package, not other tracked edits.
- `change ship --wait` without `--push` does not poll GitHub for an archive commit that exists only locally.

### REQ-cmd-change-021

`change status` SHALL fail when `.specsync/sdd.json` cannot be parsed. The error SHALL be the invalid SDD policy error. Status SHALL NOT print a briefing as if no principles file were configured.

Acceptance Criteria
- Status returns the error from `configured_principles_file` before it prints a briefing.
- The error contains `invalid SDD policy`.
- An unreadable principles file, when the policy itself parses, still does not fail status.

### REQ-cmd-change-022

`change finalize` SHALL commit the archive move when finalization succeeds. The commit subject SHALL be `chore(lifecycle): archive <id>`. The active change directory SHALL NOT remain an uncommitted rename. When the package is already archived and the commit is still missing, running finalize again SHALL commit that package and SHALL NOT fail because the state is archived. The next action SHALL tell the operator to push the archive commit before merging.

Acceptance Criteria
- After `specsync change finalize <id>` succeeds, `git log -1` contains `chore(lifecycle): archive <id>`.
- `git status --porcelain` does not show `.specsync/changes/<id>`.
- Finalize after an uncommitted archive move still creates that commit.
- The next action says to push the archive before merging.
- The command does not merge the pull request.

### REQ-cmd-change-024

`change status` and `change check` SHALL disclose a non-empty `verification_ignored_paths` list in text and status JSON, together with the limit that SpecSync cannot tell whether project tests or CI read files under those prefixes, and `change ship-status` SHALL name an invalid entry as a blocker.

Acceptance Criteria
- `change status --json` carries `summary.verification_ignored_paths` when the list is non-empty and omits it otherwise.
- `change ship-status` lists an invalid `verification_ignored_paths` entry as a blocker that names the entry and the rule, not as stale verification.
- Text status and check print `Verification ignores: <entries>` and the standing note only when the list is non-empty.
- With the list absent or empty, text and JSON output are unchanged.

### REQ-cmd-change-023

Every change JSON output that renders a single change record SHALL carry the domain's per-module approved delta declarations under a top-level `approved_deltas` array, rendered verbatim from `change::approved_delta_summaries`, and text output SHALL NOT change.

Acceptance Criteria
- `specsync change status <id> --json` and `specsync change show <id> --json` include a top-level `approved_deltas` key in every state; it is `[]` when the domain reports nothing, so a reader can tell a release without the field from a change without approved deltas.
- The same key appears in every other JSON output that renders the single-record shape: `change new`, `change answer`, `change depend` and `change supersede`. `change answer`, `change depend` and `change supersede` render `DefinitionMutationResult.approved_deltas`, built under the project lock together with `summary`, and compute nothing after persistence; `change depend` on an approved change carries the same entries `change status` reports. `change new --json` always carries an empty `approved_deltas`, because a new change is a draft. Transition outputs such as `change approve --json`, and the roster printed by `change status` without an ID, do not change.
- Each entry carries `module` and `delta_intact`; `requirements`, `sections` and `materialized` appear only when `delta_intact` is true.
- No existing key changes name, type or value; `summary` and `change list --json` gain nothing.
- Text `status` and `show` output is unchanged and prints no requirement list.

### REQ-cmd-change-025

The change CLI SHALL expose historical reconciliation as an opt-in scope request and disclose that historical file transitions remain unproven in status/show and finalize output without altering normal output.

#### Acceptance Criteria

- The command delegates all validation to the domain and never approves, verifies, archives or merges.
- JSON carries explicit unproven status for the new mode; text uses plain disclosure without printing digest-bearing internals.

### REQ-cmd-change-026

`specsync change send-back` SHALL delegate to the change module, render the persisted change and send-back record as deterministic JSON under `--json`, and in text say the approval is cancelled and name answering the scope questions again and `change approve` as the next steps.

#### Acceptance Criteria

- Text output names the change, says its approval is cancelled, and names `change answer` and `change approve`.
- JSON output carries `change` and `audit`.
- A refused send-back exits non-zero with the domain error.

### REQ-cmd-change-027

`specsync change audit --archives` SHALL also report every archived change whose own workflow-version history fails validation, through the domain's `audit_project_with_archives`, and exit non-zero when it finds one.

#### Acceptance Criteria

- `change audit --archives` exits non-zero and names the archived change when another archive's history holds a hidden workflow-version downgrade.
- `change audit` without `--archives`, with or without the global `--strict`, reports exactly what it reported before.

### REQ-cmd-change-028

`specsync change` command handlers SHALL read repository facts through the per-process repository-fact memo (REQ-git-utils-009) and committed file contents at fixed commits through the batched object reader (REQ-git-utils-010) instead of spawning one git process per read. Every handler path that commits, writes the index, moves a ref or switches branches SHALL invalidate the memo for that repository before any later read. Command output and exit status SHALL be unchanged.

#### Acceptance Criteria

- `change check --commit`, `change finalize` and `change ship` read fresh repository facts after their own commit.
- Lifecycle command output and exit codes are byte-identical to the unmemoized behavior in the existing command tests.

### REQ-cmd-change-029

`change status` and `change ship-status` SHALL report a change that is already archived upstream with the reference, the archive commit and the next step, in text and JSON, and SHALL NOT name finalize or ship as its next action. The pull-request sentence that `change status` and `change pr` print, and `.github/scripts/archive-readiness.sh` that the Archive check runs, SHALL NOT name `change ship` for such a change either, and SHALL name `change status` instead.

Acceptance Criteria
- Text output names the reference, the commit, the unarchived copy and the recovery: rebase onto that reference dropping the commit that added the copy.
- JSON readiness is not `safe`.
- With the remote default holding an archive of the change, the pull-request sentence names `specsync change status <id>` even when the stale copy carries a passing review at `HEAD` and a verification record (#902).
- `archive-readiness.sh` prints the same sentence when a remote default ref is present, using the same upstream-archive test; with no such ref, or an archive `HEAD` already contains, it keeps its classification.

### REQ-cmd-change-031

`change ship`, including `--dry-run`, SHALL refuse a change with an open task before finalizing anything. The refusal SHALL name each open task and `specsync change ship <id>` with the flags it was given. `change ship-status` SHALL report the open tasks as a blocker and SHALL NOT report the change ready to finalize. Its `Next:` SHALL name the open tasks before the ship command.

#### Acceptance Criteria

- After a passing check and review, reopening one task makes `change ship-status <id>` list an incomplete-tasks blocker with `ready_to_finalize` false. It also makes `change ship <id>` exit 1 without archiving, naming the task and `specsync change ship <id>`.
- Ticking the box and running the named `change ship` command archives the change.

### REQ-cmd-change-033

The `change ship-status` product-tip stage SHALL advertise only a `specsync change` command whose state guard admits the change's current state: `change approve` for a draft, `change check <id> --commit` for approved, implementing and verifying, and `change reopen <id> --actor <name> --reason <text>` for accepted and archived changes whose verification is no longer current.

Acceptance Criteria
- An accepted or archived change with stale verification is told to reopen, not to check.
- A draft is told to approve, not to check.
- Approved, implementing and verifying changes are still told to check.

### REQ-cmd-change-032

`change status`, `change show`, `change list` and `change ship-status` SHALL accept `--timeout <secs>`, and SHALL read `SPECSYNC_TIMEOUT` when the flag is absent. With neither, there SHALL be no deadline, as before. When the deadline passes, the command SHALL exit 124. Text output SHALL name the command, the elapsed limit, the phase and progress, that nothing was written, and the exact resume command. `--json` output SHALL be `{"error":"timeout","phase":...,"progress":...,"wrote":false,"resume":...}`.

Acceptance Criteria
- `change status <id> --timeout 0 --json` on an archived change exits 124 with the JSON shape above and changes no file.
- Rerunning the printed resume command without a timeout gives the same verdict as a run that never timed out.
- With no flag and no environment variable, behaviour and output are unchanged.

### REQ-cmd-change-relayed-decision-001

`change approve` and `change review` SHALL take an optional relayed decision through `--words`, `--where` and `--recorded-by`, recording `decided_by` from `--actor` or `--reviewer`. `change status <id>` and `change show <id>` SHALL show the effective approval's actor and the latest review's reviewer and verdict, each marked as a recorded claim, not authenticated, and any relayed decision beside the record it belongs to, followed by the shared boundary sentence. JSON output SHALL carry the same data under `recorded_claims`.

#### Acceptance Criteria

- Giving one or two of the three flags is refused before anything is written, naming every missing flag and the full command to re-run; re-running with all three records the decision.
- A relayed approval without `--actor` is refused before anything is written, naming `--actor <who decided>`.
- A relayed decision prints as `Relayed: <decided_by> said "<words>" (<where>); recorded by <recorded_by>; a relayed claim, not authenticated: it records who is said to have decided, not proof that they did.`
- Text output escapes control characters in recorded names and relayed fields, so recorded words cannot move the cursor or recolour the terminal.
- A change with no approval and no review prints neither line, and its JSON omits `recorded_claims`.

### REQ-cmd-change-034

Text `change status` and the `change ship-status` lifecycle next action SHALL name a sequence-ledger freeze before the upstream-archive step, matching JSON status.

Acceptance Criteria
- With an upstream archive and a frozen ledger, the text `Next:` line names the freeze.

### REQ-cmd-change-035

`specsync doctor` SHALL report every problem it finds in the repository's change records, each with its fix classed as safe, decision or report-only; with `--fix` it SHALL apply only the safe fixes, and it SHALL apply a late close (REQ-change-143) only to the changes named with `--close-late`, and only with a human actor and a reason.

Acceptance Criteria
- Findings cover: a change merged but never archived; an accepted change whose inputs drifted, including an `accepted` package under `.specsync/archive/changes/`; a finalize that stopped halfway, including a workflow-v1 change accepted but not archived; stale verification; and records another SpecSync version wrote (missing 5.0.1-era digest fields, workflow-v1 plans without the 6.2 sections, a newer schema, an ID that a closed-late package already holds).
- Each finding names its kind, change, reason, fix class and the exact command or doctor flag that applies the fix. Text and JSON carry the same findings.
- A check that cannot run becomes a finding that names its error, and every other finding is still reported.
- Plain `doctor` writes nothing. `--fix --dry-run` reports exactly what `--fix` would do with the same arguments and writes nothing.
- The safe fixes are the `migrate 5.0` backfill, and resuming a stopped finalize (workflow v1: `change archive`) when no other finding blocks it. Stale verification is report-only and names `change check <id> --commit`.
- `--close-late <id>` (repeatable) or `--close-late all` closes the named or every eligible change late, only with a non-empty `--actor` and `--reason`. A change named more than once is closed once. Every named change is checked before anything is written, and one refusal writes nothing and names the refused change.
- After every late close or applied fix, each remaining safe fix is revalidated against a fresh scan, and a change closed late in the same call gets no safe fix.
- A late close of a collision member says that the ledger edit needs an open change declaring `.specsync/change-sequence.json` wherever meaningful files require one.

### REQ-cmd-change-036

The resume command a timed-out read prints (REQ-cmd-change-032) SHALL split back, under a POSIX shell, into exactly the arguments of the original invocation without `--timeout`: every argument not made only of shell-safe characters SHALL be single-quoted. When `SPECSYNC_TIMEOUT` was set, the command SHALL begin with `SPECSYNC_TIMEOUT= ` so the resumed run has no deadline (SPEED-1).

Acceptance Criteria
- A resume command for arguments holding `$`, `;`, `*`, `'`, spaces and an empty argument splits back into exactly those arguments.
- With `SPECSYNC_TIMEOUT` set, the resume command starts with `SPECSYNC_TIMEOUT= specsync `; without it, it starts with `specsync `.

### REQ-cmd-change-answer-hint-001

For a draft with an unanswered interview question, text and JSON `change status` SHALL name as the next action the same `specsync change answer` command that `change approve`'s refusal names for that question (REQ-change-133), including `constraints`, which is asked once the rest of the interview is answered (DOCS-3.c).

Acceptance Criteria
- After each refusal the landing-page draft gets, text `Next:` and JSON `summary.next_action` name the command that refusal named.
- A yes-or-no question is named with `<yes|no>`, not `<answer>`, and `constraints` as `constraints none`.
- Text status for a draft whose only open question is `constraints` names that answer, not the artifacts step.

### REQ-cmd-change-relay-repair-001

`change repair-relays <id>` SHALL run `repair_relayed_decisions` and print one line for each record it repaired: the file and the record's position, then where the original was put back from, or that it was removed together with the removed value. `--json` SHALL print the repair report.

#### Acceptance Criteria

- A put-back prints `<place>: put back from <copy>`, where the place is `approvals.json approval <n>`, `review-attempts.json attempt <n>` or `review.json`, and the copy is `HEAD`, `review.json` or `review-attempts.json attempt <n>`.
- A removal prints `<place>: removed`, says that no copy of the original exists, and shows the removed value with control characters escaped.
- With nothing damaged it prints `No relayed decision in <id> needs repair.` and exits 0.
- A refusal exits non-zero and names its recovery command.
- `--json` prints `{"change": <id>, "repairs": [...]}` with each repair's `file`, `record`, `action`, and `from` or `removed`.

### REQ-cmd-change-unrun-commands-001

Text `change check` (plain and `--commit`) and `change audit` SHALL disclose configured verification commands they did not run, and their successful JSON output SHALL expose the same commands as a top-level `configured_commands_not_run` list beside `verification` or `report`. The disclosure SHALL NOT change a command's verdict or execute a configured command (SHIP-1.c.3).

Acceptance Criteria
- With one or more configured commands, text prints one stderr line beginning `note: .specsync/sdd.json configures N verification command(s) that SpecSync did not run`, using singular `command` for N=1 and plural `commands` otherwise, and includes the words `to stop this note`; stdout is unchanged.
- JSON includes every configured command once, in policy order: `verification_commands`, `component_verification_commands` by module, then `strict_verification_commands`. With none configured, the key is present as `[]`, including when `verification` is null.
- Plain and committed text checks and text audit use the same note. JSON check and audit carry the same ordered list. `change check --commit --json` prints its outcome document, carrying the same list (#839).
- The disclosure never changes exit status and never spawns a configured command.
- SpecSync's own `.specsync/sdd.json` empties only `verification_commands`; all 13 component modules and all 3 strict commands remain configured and are disclosed rather than removed to silence the note.

### REQ-cmd-change-recovery-retirement-001

The change command SHALL expose audited retirement as explicit nonacceptance and report its authority claim, replacement and remaining historical limitations without describing it as accepted.

Acceptance Criteria
- The operation requires actor, reason, replacement and authority source; repeated identical disposition is safe; retired-only dependencies and incoming semantic claims remain refused; custody is checked before relying on retirement.


- Report source-kind and per-input classification, preserve historical receipt formats, and refuse a corrupt/missing source rather than infer a weaker source.

### REQ-cmd-change-037

`specsync history <module>` SHALL print the module's history (REQ-change-160) as one Change Log table: the spec's existing table, header and rows unchanged, followed by one row per fragment written in that table's own columns, as `change check` used to append rows, with the description `<change-id>: <summary>` and a Version column numbered on from the spec's frozen `version:` (the frozen value plus the fragment's position). A spec with no Change Log table gets a `| Date | Change |` table. With `--format json` it SHALL print the module, the frozen `version:`, the table rows as written and the fragments. An unknown module, or a fragment that fails REQ-validator-048, SHALL make it exit 1 naming the module or the file.

Acceptance Criteria
- For a spec at `version: 4` whose table is `| Version | Date | Change |`, with two fragments, `specsync history <module>` prints the existing rows unchanged, then rows numbered 5 and 6 in date order.
- `--format json` lists the table rows and the fragments separately.
- An unknown module and a malformed fragment each exit 1 and name the module or the file.

### REQ-cmd-change-038

The `change` command handlers SHALL read `.specsync/sdd.json` and the change records they read (`finalization.json`, `verification.json`, `review.json`) only through the bounded project read of `util` (REQ-util-003), with a bound of 4 MiB. A read refused there, because the file leaves the project through a symbolic link, is a dangling link, is not a regular file, or is larger than the bound, SHALL be handled as that read's other read errors are, with a message that names the path and the reason, and SHALL never wait on the file or read past the bound.

Acceptance Criteria
- With `.specsync/sdd.json` a FIFO, `change audit` finishes without waiting on it.
- `tests/integration/project_reads.rs` `no_project_file_is_read_outside_the_bounded_read` finds no direct file read in this module's non-test source outside the allowed list
### REQ-cmd-change-039

`change ship-status` SHALL exit 1 whenever its report names a blocker, after printing the whole
report, for one change and for the roster. JSON output SHALL stay one document. A report with no
blocker SHALL exit 0 as before (#654).

#### Acceptance Criteria

- An approved change with no verification evidence: `change ship-status <id>` prints its
  `Blocker:` line and exits 1, and `--json` prints one document with a non-empty `blockers`
  list and exits 1.
- `change ship-status` with no id exits 1, in text and in JSON, when any listed change has a
  blocker.
- A change ready to finalize, and a closed-late change, exit 0 as before.

### REQ-cmd-change-040

`specsync change approve <id> --dry-run` SHALL print the dry run of REQ-change-163 and record nothing. It SHALL take the flags `change approve` takes and check them as the approval does. In text it SHALL print one line for each refused check, with the check's name and its message, one line for each skipped check naming the refused check it waits on, and a closing line that says whether the change would be approved and that nothing was written. With `--json` it SHALL print one document holding the change id, `dry_run: true`, `would_approve`, and `checks`: one entry per check in approval order, with its `check` name, its `result` (`passed`, `refused` or `skipped`), the `message` of a refused check and the `skipped_because` check of a skipped one. A refused `definition` entry for a draft with an unanswered interview question, and a refused `ownership` entry whose message names the `change answer … affected_specs` command that declares the owning modules, SHALL also carry `fix`: that same command as plain text, built by the code that writes it into the message and never read back out of the message; no other entry SHALL carry `fix`. A `fix` MAY hold a placeholder in angle brackets, such as `<observable outcome>` or `<yes|no>`, that the caller must fill in, so a `fix` SHALL NOT be described as safe to run as printed. It SHALL exit 0 when no check refuses and 1 when any does, and SHALL NOT print a refusal as the `error` document a real refusal prints.

Acceptance Criteria
- For a refused draft, the text names the check and its message and the command exits 1; with `--json`, stdout is one document with one `refused` entry carrying that message, and the exit code is 1.
- For a clean draft, `would_approve` is true, every check is `passed`, the exit code is 0, and the text says the change would be approved and that nothing was written.
- The first `refused` entry's `message` equals the `error` a real `change approve` with the same flags then prints.
- With `--words` and no `--where`, the `relay` check is refused with the approval's own message.
- A draft with no acceptance criterion gets a `definition` entry whose `fix` is `specsync change answer <id> acceptance_criteria "<observable outcome>"`, and the entry's `message` names that same command. A draft whose only open question is `public_contract` gets `fix` `specsync change answer <id> public_contract <yes|no>`.
- A draft with an affected path that an undeclared module's spec lists gets an `ownership` entry whose `fix` is the `change answer <id> affected_specs <modules>` command its message names. After that command is run as printed, the next dry run's `ownership` check passes.
- A `deltas`, `relay`, `state` or other refused entry has no `fix`, and the text output is the same as without the field.

### REQ-cmd-change-041

`change correct-owner --manifest` SHALL read the manifest the person names only through `read_typed_file` (REQ-util-011), with a bound of 4 MiB, so a FIFO, a device or a larger file is refused with the path and the reason instead of being waited on or read whole.

Acceptance Criteria
- A FIFO given as the manifest is refused without waiting.

### REQ-cmd-change-committed-ledger-001

`change ship-status` SHALL list the refusal of REQ-change-166 as a blocker, with the same message, and SHALL NOT report the change ready to finalize while it holds. `change ship --dry-run` SHALL refuse with that message.

Acceptance Criteria
- With one approval's actor rewritten in the working tree after review, `change ship-status <id>` lists the blocker, reports `ready_to_finalize` false and exits 1, and `change ship <id> --dry-run` refuses with the same message.
- With the file restored, `ready_to_finalize` is true again.

### REQ-cmd-change-archived-coverage-diagnostics-001

For an archived change, `change status`, `change show`, and `change audit --archives` SHALL report a present invalid `coverage.json` as an advisory warning, naming the affected archive, receipt path and safe restore action. Status and show SHALL expose the diagnostic in an optional JSON field and render the same warning in text. Archive audit SHALL include it in its existing warning list. A genuinely absent receipt SHALL produce no diagnostic. Successful coverage rows, the independently authenticated terminal state, and the exit conventions for archive warnings SHALL remain unchanged. These commands SHALL NOT repair or remove the receipt.

Acceptance Criteria
- The commands expose a warning for truncated, oversized, wrongly identified, unsupported, or unreadable receipts in both formats. Valid and genuinely absent controls preserve their current outputs.
- For an otherwise valid archive, reporting invalid auxiliary coverage does not change the terminal integrity classification or itself fail archive audit. Reporting it makes no project writes.

### REQ-cmd-change-042

`change ship-status` SHALL list the refusal of REQ-change-169 as a blocker, with the same message, and SHALL NOT report the change ready to finalize while it holds. `change ship --dry-run` SHALL refuse with that message.

Acceptance Criteria
- On the starling-shaped branch, `change ship-status <id>` lists the blocker, reports `ready_to_finalize` false and exits 1, and `change ship <id> --dry-run` refuses with the same message.
- With the lost blocks restored, `ready_to_finalize` is true again.

### REQ-cmd-change-044

Text `change status` in a shallow clone SHALL give REQ-change-173's refusal instead of the correction-ledger text.

Acceptance Criteria
- In a shallow clone deep enough for the project's workflow-v2 baseline but not for a change's recorded base commit, text `change status <id>` says the clone is shallow and names `git fetch --unshallow origin`, not "correction ledger integrity is invalid".
- In a full clone, a corrupt correction ledger keeps its own text.

### REQ-cmd-change-045

`change ship-status` SHALL list the blocker of REQ-cmd-change-042 only for a change that can still be checked, finalized or shipped, and SHALL NOT list it for an archived or retired change (#1113).

Acceptance Criteria
- On a branch that lost a requirement after its change was archived, `change ship-status <archived-id>` lists no lost-requirements blocker.
- An active change on the same branch still lists it.

### REQ-cmd-change-046

When `change ship <id>` would refuse because another open change has to be archived first, `change ship-status <id>` SHALL list that refusal's sentence as a blocker and SHALL exit 1. The sentence SHALL be the one `change ship` prints, naming the change to archive first and the one command. `ready_to_finalize` SHALL be false while the blocker holds. This SHALL hold before a review is recorded for the change that cannot ship yet. The `Next:` line SHALL name that same command, so it points at the earlier change, and SHALL NOT name `change ship` or `change review` for the change that cannot ship yet. A change that is the one to archive first, and an archived or retired change, SHALL NOT gain this blocker (#1164).

#### Acceptance Criteria

- Two open changes, the later one checked with `--commit` and not yet reviewed: `change ship-status <later>` exits 1, a blocker equals the sentence `change ship <later> --dry-run` prints, and `Next:` names the earlier change rather than `change review <later>`.
- After that review is recorded and the later change would otherwise be ready to finalize, `change ship-status <later>` still exits 1, `ready_to_finalize` is false, the blocker is still that sentence, and `Next:` still names the earlier change rather than `change ship <later>`.
- `change ship-status` of the change that has to be archived first does not list that sentence as a blocker.

### REQ-cmd-change-047

The Archive gate SHALL report a pull request that holds no SpecSync change workspace with its own sentence, "No SpecSync change workspace on this pull request. If it changes product code, consider whether it needs a change; docs and CI-only pull requests are fine.", and SHALL exit 0, instead of the all-archived sentence that reads as if the pull request carried changes and they were archived (#1184). The sentence `.github/scripts/archive-readiness.sh` prints when no change workspace is open, and the sentence `pull_request_archive_sentence` in `src/commands/change.rs` returns for the same case, SHALL be word for word the same. `change pr` and `change ship` SHALL keep reading that sentence as "nothing left to archive" and name their ready next action for it.

#### Acceptance Criteria

- With no change workspace, `.github/scripts/test-archive-readiness.sh` runs the gate and gets the zero-workspace sentence with exit 0, and never the all-archived sentence.
- `pull_request_archive_sentence(&[])` equals the zero-workspace sentence exactly; its Rust test pins the sentence and pins that it contains neither "All changes are archived" nor "not finished".
- An empty `deltas/` husk, which is not an open change, also gets the zero-workspace sentence and exit 0.
- With an open change workspace the gate is unchanged: it still refuses with the "This pull request is not finished..." sentence, exits 1, and names one change and one command.

### REQ-cmd-change-048

Affected-paths shape validation. `change new` and `change ready` SHALL validate
every `affected_paths` entry against the repository: an entry SHALL be an
existing repo-relative file path, or a directory prefix that exists and is
explicitly allowed (trailing slash), and an entry that is neither SHALL refuse
at `change new` and name a finding at `change ready` that quotes the offending
entry, for example `affected_paths entry is not a path: '<entry>'`. An entry
whose text contains characters that cannot appear in a repo-relative path
prose pattern (a space followed by a lowercase word, a semicolon, or a
parenthesis) SHALL draw a warning at `change approve` and `change check`
output naming the entry as prose-looking.

#### Acceptance Criteria

- `change new` with an affected_paths entry that is not an existing repo-relative path or allowed directory prefix refuses, quoting the entry.
- `change ready` on a draft whose affected_paths hold such an entry names a finding quoting the entry, before any approval.
- An entry that exists as a file or an allowed existing directory prefix passes unchanged.
- A prose-looking entry (spaces followed by words, semicolons, parentheses) draws a warning at approve and check naming the entry.

### REQ-cmd-change-049

Ship-status coverage truth. `change ship-status <id>` SHALL run the same
meaningful-changed-paths-versus-affected-paths coverage comparison that
`change audit --strict` runs, and SHALL report `ready_to_finalize: true` and
the ready sentence only when that coverage passes; when changed meaningful
paths are not covered by the change's affected_paths, ship-status SHALL name
the uncovered paths as a blocker and SHALL exit 1, with the same finding
sentence audit prints.

#### Acceptance Criteria

- A change whose affected_paths miss changed meaningful paths: `change ship-status` exits 1, `ready_to_finalize` is false, and the blocker quotes the uncovered paths, matching `change audit --strict`'s sentence.
- The same change with correct affected_paths: ship-status reports ready as before.
- A docs-only or fully-covered change shows no new blocker.

### REQ-cmd-change-050

Review staleness ignores Chough session bookkeeping. The review staleness
check SHALL ignore the same path set that verification staleness ignores:
`.chough/archive/`, `.chough/bugs/` and `.chough/sessions/`. Committing or
modifying files only under those paths after a review is recorded SHALL NOT
mark the review stale, and `change ship` and `change finalize` SHALL proceed
when the reviewed implementation files are untouched. Any file outside the
ignored set keeps marking the review stale exactly as today.

#### Acceptance Criteria

- Record a review on a clean tree, then commit a change only under `.chough/sessions/` (for example a session record or evidence file): `change ship <id>` does not refuse with a stale-review error.
- The same holds for files under `.chough/archive/` and `.chough/bugs/`.
- Committing a file outside the ignored set still marks the review stale and ship refuses, as today.
- `change status` shows the review staleness ignore-set equal to the verification one.

### REQ-cmd-change-051

The archive-readiness warning distinguishes carried archives from no change ever present. On a pull request whose diff adds files under `.specsync/archive/` — a change the PR demonstrably carried and shipped — the zero-workspace warning SHALL NOT advise adding a change; it SHALL instead name the carried archive (for example `A SpecSync change was carried and archived by this pull request (.specsync/archive/...) — nothing to add.`) and still exit 0. Only a PR that changes product code with no change package ever present — no archive additions and no active workspace — receives the existing `No SpecSync change workspace on this pull request. If it changes product code, consider whether it needs a change; docs and CI-only pull requests are fine.` advice. The shell sentence in `.github/scripts/archive-readiness.sh` and `pull_request_archive_sentence` in `src/commands/change.rs` SHALL stay word for word in step (#1184's constraint), including the new archive-carrying sentence. The distinction is a text-mode sentence: `--json` carries the structured fields (`archive_carried`, workspace state, blockers) from which the distinction is derivable, not the sentence itself.

#### Acceptance Criteria

- A PR diff that adds `.specsync/archive/...` files with no active workspace gets the carried-archive sentence, never the add-a-change advice, and the gate still exits 0.
- A product-code PR with no archive additions and no workspace still gets the existing zero-workspace advice, exit 0 unchanged.
- The shell and Rust sentences match word for word for both the zero and carried-archive cases.
- The distinction is a text-mode sentence; `--json` carries the structured fields (`archive_carried`, workspace state, blockers) and not the sentence itself.

### REQ-cmd-change-052

When `change check` is given `--allow-loss <digest>`, the command SHALL pass that digest to the change-check invocation, including a check that also has `--commit` or `--push`. A check without the flag SHALL pass no digest. A refusal that names the command to re-run SHALL include `--allow-loss` and the digest when the flag was given.

#### Acceptance Criteria

- A committing check with `--allow-loss` builds the invocation with that digest.
- A plain check builds the invocation with no digest.
