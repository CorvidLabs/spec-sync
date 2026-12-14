---
change: speed-up-strict-check-run-scoped-memos-warm-thread-git-coverage-overlap-t4-validation-record-pools-ring-sha-256-and-one
artifact: delta
module: change
---

## MODIFIED

### SPEC SECTION Public API

**Exported Constants**

| Name | Description |
|------|-------------|
| `RECORDED_CLAIM_BOUNDARY` | The words `change status` prints beside an approval's actor and a review's reviewer: a recorded claim, not authenticated |
| `RELAYED_CLAIM_BOUNDARY` | The boundary sentence printed with every relayed decision, shared word for word with Chough |
| `LESSON_BUNDLE_FILE` | Filename of the lesson bundle written into an archive, shared with the command layer so the two cannot name different files |
| `READ_TIMEOUT_EXIT_CODE` | Exit status (124) of a read-only lifecycle command stopped by its `--timeout` deadline (REQ-change-137) |
| `SDD_VERSION` | Current SDD project-layout version written by initialization |
| `SPEC_HISTORY_DIR` | `history`, the directory beside a module's spec that holds its history fragments (REQ-change-160) |

**Exported Types**

| Type | Description |
|------|-------------|
| `ReadDeadline` | When a read must stop and the limit it was given; copied to worker threads |
| `ReadDeadlineGuard` | Clears this thread's read deadline when dropped (REQ-change-137) |
| `ChangeState` | Delivery lifecycle including retired terminal nonacceptance; retired grants no dependency or succession credit |
| `ChangeKind` | Deterministic policy classification for feature, bug fix, refactor, migration, documentation, and operations work |
| `ArtifactKind` | Built-in or custom adaptive companion artifact selection |
| `UpstreamArchive` | What the remote default says about an archive of a change this branch holds unarchived: `Archived` with the reference and the commit on it that archived the change (#694), or `CannotTell` with the reference and selected project root when its archived state records could not be read (REQ-change-142, #946) |
| `SddPolicy` | Versioned enforcement, path, verification-command, template, and principles configuration, plus the opt-in `verification_ignored_paths` directory prefixes left out of the verification project-input digest (empty by default and omitted when empty) |
| `SuccessionObligation` | Definition-bound predecessor path, canonical owner module, and full predecessor entry digest |
| `SupersedesEdge` | Durable predecessor ID and its sorted semantic succession obligations |
| `AcceptanceOwnerCorrection` | Sequenced human-authored exact path/module ownership correction for acceptance evidence |
| `ChangeRecord` | Durable machine state for one change workspace, including an explicit legacy-or-single-workflow version and omitted-when-empty supersedes/correction evidence |
| `LegacyArchiveBaselineV1` | Definition- and closing-bound authority, cutoff, and sorted legacy archive subtree entries |
| `LegacyArchiveBaselineEntryV1` | Archive ID, canonical dated path, unique introduction commit, and exact subtree digest |
| `CreateChangeRequest` | Validated creation inputs grouped for CLI, imports, and agent clients |
| `CheckInvocation` | The `--strict`, `--commit` and `--push` flags of one `change check`, so a refusal names that exact command to re-run |
| `ApprovalRecord` | Actor claim, timestamp, gate, digest, optional note, optional backward-readable portable-pair metadata, the optional per-module semantic delta body digests a definition gate approved, and the optional `relayed_by` decision an agent relayed; the digest binds content, never the actor |
| `RelayedDecision` | Shared relayed-decision claim: `decided_by`, verbatim `words`, `where` (including any relay chain) and `recorded_by`; all four required, non-blank and at most 4096 bytes, with `null` and unknown keys refused on read; covered by no digest |
| `RecordedClaim` | Status projection of the effective definition approval or the latest scoped review: gate, named actor or reviewer, review verdict, optional relayed decision; carries no digest |
| `RelayRepair` | One relayed decision `repair_relayed_decisions` put back or removed: `file`, the record's 1-based position in it, `action` (`put_back` or `removed`), the copy it came `from` for a put-back, and the damaged value it `removed` for a removal |
| `RelayRepairReport` | What `repair_relayed_decisions` did to one change: the change id and its repairs; empty repairs means nothing was damaged and nothing was written |
| `ApprovedScopeV1` | Canonical stable intent, acceptance contract, risk declarations, and affected scope bound by one human approval |
| `NonMaterialScopeChangeCategory` | Closed implementation, test/evidence, canonical-materialization, and lifecycle-metadata classification set |
| `NonMaterialScopeChangeV1` | Path and concise evidence-backed classification for one approval-preserving migration change |
| `ScopeApprovalMigrationV1` | Historical embedded migration shape retained only to authenticate the allowlisted CHG-0068 anchor blob; it is not accepted as a general live projection bridge |
| `ScopeAdoptionSourcePreimageStatus` | Explicit declaration that the one allowlisted legacy approval preimage is unavailable |
| `ScopeAdoptionEquivalenceClaim` | Explicit declaration that the allowlisted adoption makes no cryptographic equivalence claim |
| `ScopeAdoptionAnchorV1` | Exact historical commit, approval index, and approval-ledger blob digest |
| `ScopeAdoptionAuthorizationV1` | Actor, recording time, and truthful reason for the one allowlisted adoption exception |
| `ScopeAdoptionV1` | Frozen adopted stable scope, anchor, authorization, and non-material classification evidence |
| `DefinitionApprovalPairRole` | Current/full or legacy/projected role for one marked portable definition member |
| `DefinitionApprovalPairV1` | Versioned pair identity, projection, role, change/correction coordinates, event index, and both digests |
| `ReopenRecord` | Immutable audit event preserving superseded closing approval, prior verification, actor, reason, transition, stale/current input digests, the staleness cause when the digests are equal, and an optional exact remote-default Git anchor when reopening a recorded review-workspace mismatch |
| `ReopenCauseV1` | Why accepted evidence was stale despite matching inputs: unanchored verification or unreconstructible legacy acceptance; absent means inputs drifted |
| `recorded_verification_is_current` | Whether a change's recorded verification still matches the tree and plan on disk, as a content question; missing or unreadable evidence is not current |
| `recorded_verification_commit_contains_change_work` | Whether the recorded verification commit contains the change's current work — the contents of its `affected_paths` and any canonical specs it materialized; uncommitted `.specsync/` evidence alone is not a failure; a missing commit is not compared (#535, REQ-change-157) |
| `ReopenResult` | Deterministic change-plus-audit result returned by the reopen transition |
| `AppliedDeltaItem` | One block a change's delta put into a canonical spec or requirements file: module, target, key and body, listed by a send-back |
| `SendBackRecord` | Immutable audit event for one send-back to draft: actor, reason, timestamp, prior and new state, the number of approvals before it, the number of scoped review attempts before it (absent on a send-back recorded before #960), whether canonical text had been applied, and the applied items |
| `SendBackResult` | Deterministic change-plus-audit result returned by the send-back transition |
| `ReopenBackfillReport` | Per-change repair, skip, and failure detail for a `migrate 5.0` ledger backfill |
| `CorrectionField` | Closed supported accepted-metadata field set: public contract and architecture risk |
| `CorrectionRecord` | Immutable sequenced metadata correction with original/effective values, actor, reason, artifacts, prior evidence, and portable digest chain |
| `EffectiveChangeDefinition` | Validated projection of original answers/artifacts plus ordered corrections |
| `CorrectionResult` | Deterministic corrected change, event, effective definition, history, and gate-summary projection |
| `DefinitionMutationResult` | Crate-private successful definition mutation plus the effective definition, correction history, normal/strict summaries and approved delta summaries built inside its persistence transaction |
| `ApprovalLedger` | Ordered portable approval, allowlisted scope-adoption, and reopen and send-back history |
| `CommandEvidence` | Evidence for one verification step (in-process spec↔code sync); a failed step carries a bounded `output` with the findings that failed it, omitted on success (#640) |
| `AcceptanceInputKind` | Canonical file, symlink, gitlink, missing, or non-file topology kind |
| `AcceptanceInputEntryV1` | Bounded path, kind, mode, payload digest, full-entry digest, and sorted owners for one accepted input |
| `AcceptanceManifestV1` | Versioned sorted per-input acceptance manifest |
| `SemanticSuccessionTupleV1` | Exact predecessor, path, module, old-entry digest, and new-entry digest transition |
| `SemanticSuccessionEvidenceV1` | Versioned sorted one-to-one closing evidence for approved supersedes obligations |
| `VerificationRecord` | Commit-bound verification result with separate stable-scope and volatile-execution digests, commands, requirement coverage, and optional acceptance manifest/succession evidence |
| `ScopedReviewVerdict` | Explicit passing or blocking conclusion for one scoped human review |
| `ScopedReviewProvenanceProvider` | Stored provenance-provider declaration; identity authentication requires separately enforced external policy |
| `ScopedReviewProvenanceV1` | Versioned required GitHub Actions check binding carried by review evidence |
| `ScopedReviewRecord` | Stable reviewer claim, required-check provenance, explicit verdict, implementation commit, scope/execution/workspace digests, review timestamp bound before finalization, and the optional `relayed_by` decision, which the finalization review digest leaves out |
| `ScopedReviewCurrency` | Three-valued answer to whether a recorded scoped review still holds: current, stale carrying what moved, or unavailable when the guarantee could not be evaluated at all |
| `reason` | Why a scoped review is not current, for the callers that render a blocker or a warning |
| `FinalizationRecord` | Automated non-approval evidence binding implementation commit/tree, contract/workspace/closing/review digests, archive identity, and a domain-separated finalization digest |
| `ChangeReadScope` | Crate-private invocation guard that owns one bounded read-only lifecycle snapshot |
| `InterviewQuestion` | Stable deterministic question with choices and recommendation |
| `LessonBriefing` | One module context that already holds substantive lessons: path, line count, bounded excerpt, and whether the excerpt was cut |
| `OpenChangeBriefing` | Lessons for the change's modules plus the configured principles file, computed when a change is opened and never stored on the record |
| `PrinciplesBriefing` | The project's principles file: path, bounded excerpt, whether the excerpt was cut, and whether the file could not be read |
| `TerminalEvidenceValidity` | State-aware exact, successor-covered, provisionally-covered, stale, authenticated-history, or corrupt-history evidence conclusion |
| `TerminalEvidenceSummary` | Shared terminal validity plus optional fail-closed reason |
| `ProvisionalCoverageSummary` | One input an archive recorded as covered for now: its path, the covering change, that change's present state, and a warning when the covering change ends without valid explicit succession for the input (#657) |
| `TerminalEvidenceResult` | Change ID paired with its shared terminal-evidence summary |
| `HandoffReadiness` | `Safe`, `Conditional`, or `NotYet`: whether clearing context now loses anything the lifecycle has not recorded; serialized kebab-case, printed as `safe` / `conditional` / `not yet` |
| `HandoffSummary` | Readiness, a plain-language reason, the `specsync change status <id>` resume command, and the steps to take before clearing; carries no digest |
| `HandoffSignals` | The complete, digest-free input to `classify_handoff`: state, workflow version, sequence-ledger freeze, open questions, artifact completeness, approval/correction validity, uncommitted scoped edits, verification/review currency, stale legacy terminal evidence, and a corrupt archive (`corrupt_archive`) |
| `CorruptArchive` | Where an archived record whose terminal evidence is `corrupt-history` can be restored from: `DiffersFromHead` (the package differs from `HEAD`), `DamageCommitted` (it matches `HEAD` but not the commit that archived it), or `OutsidePackage` (it still matches that commit, or no package or repository can answer, so the failing evidence lies elsewhere); holds a project-relative path at most, never a digest (#880) |
| `ChangeSummary` | Human/agent status projection with approval health (the approved scope and the semantic delta bodies the approval recorded)/current scope digest, plain-language material expansion, the modules whose approved delta body changed after approval, validator plan, scoped-review freshness, the validated `verification_ignored_paths` list (omitted when empty or invalid), exactly one next action, a handoff verdict, optional terminal evidence, and archive coverage rows or an optional warning when a present receipt is invalid |
| `ApprovedDeltaSummary` | One module's semantic delta as the current definition approval covers it: module, a three-valued `delta_intact` (true, false, or null when no definition approval in the ledger recorded a delta binding), and, only when `delta_intact` is true, the declared requirement IDs, declared spec sections and whether the canonical spec already carries that body, or a `declarations_error` when the body is intact but the current delta grammar refuses it |
| `DeltaDeclarations` | Sorted `added`, `modified` and `removed` keys parsed from `### REQUIREMENT` or `### SPEC SECTION` delta item headings, never from prose |
| `SddCheckReport` | Unified lifecycle errors, warnings, checked-change count, and terminal-evidence results |
| `UnreadableChange` | One active-change workspace that exists on disk but could not be read, carrying its directory identity and a reason naming the offending path |
| `ChangeRoster` | The active-change roster as two separate facts: the records that were read and the workspaces that could not be, so absence and unreadability cannot share a value |
| `LifecycleCommitScope` | Crate-private answer to what one change's lifecycle commit may stage: the untracked paths the lifecycle wrote or the change owns, and the runtime files (lock, transaction journal) it must neither stage nor report |
| `LateCloseRecord` | What a late close writes beside the package it moved: actor, reason, timestamp, the state the package still holds, workflow version, the path it came from, the remote default reference and commit, the commit that merged it and its date, `verified: false`, and any dropped collision acknowledgement (REQ-change-143) |
| `LateCloseCollision` | The acknowledged sequence collision a late close removed from `.specsync/change-sequence.json` because its member left the enumerated directories (REQ-change-143) |
| `DoctorRequest` | What `specsync doctor` was asked to do: `fix`, `dry_run`, the IDs (or `all`) to close late, and the actor and reason a late close needs (REQ-cmd-change-035) |
| `HistoryFragment` | One change's record in a module's history: change id, `YYYY-MM-DD` date and one-line summary (REQ-change-160) |
| `SpecHistory` | A module's whole history for `specsync history`: module, spec path, frozen `version:`, the Change Log table header and rows as written, and the fragments in date then change-id order (REQ-cmd-change-037) |
| `ApprovalDryRun` | What `change approve --dry-run` found: the change id, `dry_run: true`, `would_approve`, and one `ApprovalCheckReport` per check in approval order. Nothing was written to produce it (REQ-change-163) |
| `ApprovalCheckReport` | One check of an approval dry run: its stable `check` name, its `result`, the `message` of a refused check in `change approve`'s own words, the `skipped_because` check of a skipped one, and for a refused `definition` or `ownership` check whose message names the command that fixes it, that command as `fix`, which may hold a placeholder (REQ-change-163, REQ-cmd-change-040) |
| `ApprovalCheckResult` | How one check of an approval dry run ended: `Passed`, `Refused` or `Skipped`, serialized in lower case (REQ-change-163) |
| `DoctorReport` | Every finding, whether it was a dry run, and the actions `--fix` applied, would apply, skipped or failed; `is_clean` is false when an action failed |
| `DoctorFinding` | One problem doctor found: its kind, change (or none for the project), location, reason and fix |
| `DoctorFix` | A finding's fix: its class, the exact command or what to edit, and an optional alternative a person may choose |
| `DoctorFixClass` | `safe` (`doctor --fix` applies it), `decision` (`--close-late` with `--actor` and `--reason`) or `report-only` |
| `DoctorAction` | One thing `doctor --fix` did, or with `--dry-run` would do: kind, change, outcome and detail |

| `RetirementRecord` | Explicit unproven nonacceptance event binding original raw state/package, historical receipt anchor, actor/source claims and complete current replacement custody |
| `RetirementCustodyEntry` | Exact historical path/digest/owners and current replacement signed path/digest/owners, preserving every prior input obligation |
| `RetirementSourceKind` | Explicit accepted-receipt or committed-audited-reopening-unproven source; neither authenticates human authority |
| `RetirementCustodyClassification` | Same signed owners or the retirement-only unchanged exact ordinary-file/current named-owner classification |

**Exported Functions**

| Function | Parameters | Returns | Description |
|----------|------------|---------|-------------|
| `retire_change` | root, id, actor, reason, replacement, authority_source | Result<ChangeRecord, String> | Retire only intact audited-reopened intent under explicit nonacceptance with a genuinely accepted fresh custodian for every prior input; atomic/recoverable package move, idempotent same disposition, committed-history tamper refusal |
| `retire_change_with_source` | root, id, actor, reason, replacement, authority_source, source_kind | Result<ChangeRecord, String> | Explicit schema-v2 source selection; committed reopening proves only retained ancestor package custody, never Accepted transition validity |
| `validate_retirement` | root, record | Result<(), String> | Authenticate retained original package, committed disposition and receipt integrity, and prove custody still holds: every retained input is bound to the frozen prior manifest and still carried under its recorded signed owners in the custodian's authenticated evidence — the current acceptance, or the last accepted manifest during an audited post-acceptance reopen — with receipt classifications read as historical fact. The custodian's own freshness stays terminal-evidence data on its record, so the reopen remedy stays reachable (#1021); supplies no acceptance credit |
| `retirement_record` | root, record | Result<RetirementRecord, String> | Read disposition details after caller validates retirement custody |
| `retirement_next_action` | root, record | String | Explain explicitly unproven nonacceptance and any invalid custody hold |
| `spec_history_dir` | `spec_path: &Path` | `PathBuf` | The `history/` directory beside a spec |
| `history_fragment_path` | `spec_path: &Path, change_id: &str` | `PathBuf` | Where a change's fragment for that spec's module lives (REQ-change-159) |
| `history_fragment_content` | `change_id: &str, date: &str, summary: &str` | `String` | The fragment `change check` writes, with the summary folded to one line |
| `parse_history_fragment` | `file_name: &str, content: &str` | `Result<HistoryFragment, String>` | Parse one fragment, refusing a name that is not `<change-id>.md`, missing or mismatched `change:`, a `date:` that is not a calendar date, and an empty or multi-line summary (REQ-change-160) |
| `scan_history_fragments` | `root: &Path, spec_path: &Path, spec: &str` | `(Vec<HistoryFragment>, Vec<String>)` | Every valid fragment beside the spec in date then change-id order, and one error per invalid entry or per change also recorded by a Change Log row, naming the file (REQ-validator-048) |
| `read_spec_history` | `root: &Path, module: &str` | `Result<SpecHistory, String>` | Resolve the module's spec through the registry-aware resolver and read its frozen table and fragments; an unknown module or an invalid fragment is an error naming it (REQ-cmd-change-037) |
| `render_spec_history_table` | `history: &SpecHistory` | `String` | The frozen table unchanged, then one row per fragment in its columns, the Version column numbered on from the frozen `version:`; a Date and Change table when the spec has none (REQ-change-021) |
| `run_doctor` | `root: &Path, request: &DoctorRequest` | `Result<DoctorReport, String>` | Scan the change records; with `--fix`, apply the late closes named with `--close-late` (all or nothing, or every eligible one for `all`) and then every safe fix; with `--dry-run`, report them and write nothing. Planning and the locked write boundary reject destination symlink components, including dangling links, and name recovery. A refused late close is an error and writes nothing (REQ-cmd-change-035, REQ-change-143) |
| `is_only_closed_late` | `root: &Path, id: &str` | `bool` | Whether only a closed-late package holds `id` (no active workspace, no archive package records it); status and ship-status report the closed-late record only then (REQ-change-143) |
| `closed_late_record` | `root: &Path, id: &str` | `Option<(PathBuf, Result<LateCloseRecord, String>)>` | The closed-late package for `id` under `.specsync/archive/closed-late/` and its `late-close.json` (REQ-change-143) |
| `is_canonical_commit_id` | `value: &str` | `bool` | Crate-private: whether `value` is a full commit id as SpecSync records one (40 lowercase hex digits, SHA-1). A commit identity read from a change record reaches Git as a revision only when it passes (REQ-change-013) |
| `archived_review_is_settled_by_finalize` | `root: &Path, record: &ChangeRecord` | `bool` | Crate-private: whether an archived change's scoped review is settled by the finalize that archived it, so ship-status reports the review stage as done by finalize and suggests no review. True only for a workflow-v2 archive that authenticates and still holds the finalization record binding the review; a workflow-v1 archive, closed by `accept` and `archive`, is never settled by finalize (#1038) |
| `OwnAcceptedEvidence` | enum | `Current`, `Stale`, `ReopenUnavailable(String)`, `ReopenBlocked(String)`, `Unreadable(String)`, `Corrupt` | Crate-private verdict on an accepted or archived change as `change reopen` judges it. `ReopenUnavailable` directs the operator to a checkout with the original implementation history. `ReopenBlocked` reports the refusal from validating the accepted workspace. `Corrupt` uses the restore from the `corrupt-history` lifecycle next action (#922). |
| `own_accepted_evidence` | `root: &Path, record: &ChangeRecord` | `Result<OwnAcceptedEvidence, String>` | Crate-private: asks the validator that judges accepted and archived inputs, read-only, whether the change's own accepted evidence is current; `Unreadable` when `verification.json` cannot be loaded. ship-status names `change reopen` only when it is `Stale` (#922) |
| `finalization_would_resume` | `root: &Path, record: &ChangeRecord` | `Result<(), String>` | Crate-private: whether `change finalize` would resume this accepted change, by the checks it makes before it resumes, without writing; ship-status calls such a change ready to finalize (#933) |
| `finalize_change_stopping_after_acceptance` | `root: &Path, id: &str` | `Result<PathBuf, String>` | Test-only, crate-private: `finalize_change` stopped after acceptance and before the archive move, as an interrupted finalization leaves the change (#933) |
| `closed_late_sentence` | `root: &Path, id: &str` | `Option<String>` | The one sentence every verb gives for a closed-late change: who closed it, when and why, the commit that merged it, never re-checked and not verified, and never approved for a draft (REQ-change-143) |
| `begin_read_deadline` | `limit_secs, command, resume, json` | `ReadDeadlineGuard` | Give this thread's read-only command a deadline; past it, `check_read_deadline` reports the phase and the resume command and exits 124 (REQ-change-137) |
| `begin_worker_read_deadline` | `deadline: Option<ReadDeadline>` | `ReadDeadlineGuard` | Give a prefetch worker the command's deadline; a worker stops taking work instead of reporting |
| `check_read_deadline` | `phase, done, total` | `Result<(), String>` | Call between items of a long read phase; past the deadline the command's thread flushes its read caches, reports and exits 124, and a worker gets `Err` |
| `current_read_deadline` | — | `Option<ReadDeadline>` | This thread's deadline, to hand to a worker |
| `read_deadline_passed` | — | `bool` | Whether this thread's deadline has passed |
| `read_timeout_secs` | `flag: Option<u64>` | `Option<u64>` | `--timeout` when given, else `SPECSYNC_TIMEOUT` when it is a whole number of seconds, else none (REQ-cmd-change-032) |
| `accept_change` | `root, id, actor, note` | `Result<ChangeRecord, String>` | Record closing approval and atomically apply semantic deltas only when not already canonical |
| `acceptance_entries` | `root: &Path, record: &ChangeRecord` | `Vec<AcceptanceInputEntryV1>` | Accepted acceptance-input entries, so `change show --json` can surface the `specsync.acceptance-entry.v1` digests `change supersede --digest` requires; empty when evidence is absent |
| `record_refused_attempt` | `root: &Path, record: &ChangeRecord, reason: &str` | `Result<(), String>` | Append a `passed: false` attempt carrying the refusal reason to the change's `verification-attempts.json` (#847); never writes `verification.json` or moves the recorded state |
| `accumulated_lessons` | `root, modules` | `Vec<(String, usize)>` | Substantive-prose line count for each module context that holds any, so a new change can be pointed at what its modules already learned |
| `active_change_id` | `root` | `Option<String>` | The change a bare lifecycle command acts on: the single active approved/implementing/verifying record — the same states `check_change` selects — or none |
| `add_acceptance_owner_correction` | `root, id, path, module, actor, reason` | `Result<ChangeRecord, String>` | Append one audited exact canonical owner correction to a reopened already-applied change |
| `add_acceptance_owner_corrections` | `root, id, entries, actor, reason` | `Result<ChangeRecord, String>` | Validate every exact path/module owner correction, then append all as sequenced audit entries in one transactional write |
| `add_dependency` | `root, id, dependency` | `Result<ChangeRecord, String>` | Production domain API that validates ledger health under lock, declares ordering between active changes, and invalidates stale approval digests |
| `add_dependency_with_snapshot` | `root, id, dependency` | `Result<DefinitionMutationResult, String>` | Crate-private command path that returns the dependency mutation with its full in-transaction machine snapshot |
| `add_missing_acceptance_owner_corrections` | `root, id, module, actor, reason` | `Result<ChangeRecord, String>` | Discover production-source affected paths lacking canonical ownership for a module and append them as one transactional batch |
| `add_supersedes_obligation` | `root, id, predecessor, path, module, predecessor_entry_digest` | `Result<ChangeRecord, String>` | Production domain API that validates ledger health under lock, then adds one definition-bound semantic succession obligation to a draft |
| `add_supersedes_obligation_with_snapshot` | `root, id, predecessor, path, module, predecessor_entry_digest` | `Result<DefinitionMutationResult, String>` | Crate-private command path that returns the supersession mutation with its full in-transaction machine snapshot |
| `adopt` | `root, dry_run, source` | `Result<Vec<String>, String>` | Preview or atomically enable SDD — writing an enabled policy when none exists and flipping `enabled` on one written off by `init`, failing closed on a policy it cannot parse — activate workflow v2 without stranding cutoff-ineligible legacy records or rewriting legacy policy, and import OpenSpec or Spec Kit artifacts |
| `answer_question` | `root, id, question, answer` | `Result<ChangeRecord, String>` | Production domain API that validates ledger health under lock, then persists an interview answer and updates adaptive artifacts |
| `answer_question_with_snapshot` | `root, id, question, answer` | `Result<DefinitionMutationResult, String>` | Crate-private command path that returns the answer mutation with its full in-transaction machine snapshot |
| `approval_current_for_guidance` | `root, record` | `bool` | Whether an approved, implementing, or verifying change's definition approval still covers its approved scope and the semantic delta bodies it recorded — the predicate behind `ChangeSummary.approval_valid` — for human next-action guidance without printing a digest |
| `approved_delta_summaries` | `root, record` | `Vec<ApprovedDeltaSummary>` | Per-module approved delta declarations for an approved, implementing or verifying change whose scope approval is current, read from the same bytes the delta-binding comparison digests, shared with `ChangeSummary` within one read scope; empty in every other state |
| `approve_definition` | `root, id, actor, note` | `Result<ChangeRecord, String>` | Validate and record an ordinary mandatory definition approval |
| `approve_definition_dry_run` | `root, id, actor, note, portable_v501, relay` | `ApprovalDryRun` | Say whether `change approve` would accept the change, and write nothing: walk the approval's own ordered checks, report the first problem from each one that can run, and name each skipped check with the refused check it waits on. `relay` is the relayed decision or the refusal of its flags. It takes no lifecycle lock and recovers no interrupted write; the baseline binding and a relayed decision's version raise stay in memory (REQ-change-163) |
| `approve_definition_portable_v501` | `root, id, actor, note` | `Result<ChangeRecord, String>` | Atomically record the marked current/5.0.1 portable definition pair |
| `approve_definition_with_relay` | `root, id, actor, note, portable_v501, relayed_by` | `Result<ChangeRecord, String>` | Record a definition approval (or the portable pair) carrying an optional relayed decision; a relay whose `decided_by` is not the explicit `--actor` is refused before anything is written. It walks the ordered checks `approve_definition_dry_run` walks, returns the first refusal, then writes (REQ-change-163) |
| `archive_change` | `root, id` | `Result<PathBuf, String>` | Move an accepted workspace into the dated archive |
| `approvals_ledger_held_by_history` | `root, record` | `Result<(), String>` | Crate-private. Whether the change's `approvals.json` is held by Git history: committed at `HEAD` and equal to it, except an accepted change's uncommitted closing records, with every version committed along `HEAD`'s first-parent history extending the one before it, relay-blind. The refusal names the file and the way out. Finalize, ship and archive ask it before they write; ship-status lists its refusal as a blocker (REQ-change-166, REQ-cmd-change-committed-ledger-001) |
| `ledger_refusal_is_committed_by_check` | `refusal, id` | `bool` | Crate-private. Whether the way out an `approvals_ledger_held_by_history` refusal names is `change check --commit`; ship-status puts any other refusal first and makes its way out the next step (REQ-cmd-change-committed-ledger-001) |
| `ensure_working_ledger_keeps_committed_records` | `root, record` | `Result<(), String>` | Crate-private. `change check --commit` (`run_checked_commit`) asks it before writing anything: a working `approvals.json` that changes or drops a record committed at `HEAD` is refused with the restore finalize names; one that only adds records, or is not committed yet, passes (#1120) |
| `artifacts_complete_for_guidance` | `root, record` | `bool` | Lightweight selected-artifact completeness for human next-action guidance without digest loaders |
| `audit_project` | `root: &Path` | `SddCheckReport` | Active workspaces + living policy/spec coherence only — does not rewalk archived terminal evidence. A duplicated requirement ID in a living `requirements.md` is an error and is named |
| `audit_project_with_archives` | `root: &Path, archives: bool` | `SddCheckReport` | `audit_project`, and with `archives` also every archived change's own workflow-version history, each failure named by change ID; the walk finalize no longer repeats (REQ-change-124). Duplicate requirement IDs are reported whether or not `--archives` is set |
| `backfill_reopen_digests` | `root: &Path, dry_run: bool` | `Result<ReopenBackfillReport, String>` | Backfill 5.1 reopening digest fields on 5.0.1-era ledgers with verified, idempotent, dry-run-aware writes |
| `begin_change_read_scope` | `root: &Path` | `ChangeReadScope` | Install one invocation-scoped read snapshot for list/show/status and project reports |
| `check_change` | `root, optional id` | `Result<Option<VerificationRecord>, String>` | Select one approved/implementing change, materialize its canonical deltas, and compare this change's specs to code |
| `check_change_with_strict` | `root, optional id, strict` | `Result<Option<VerificationRecord>, String>` | Run `check_change` with warnings failing as they do under `specsync check --strict` |
| `check_change_as` | `root, optional id, invocation: CheckInvocation` | `Result<Option<VerificationRecord>, String>` | Run `check_change_with_strict` for one known invocation, so an open-task refusal names that invocation's own command line, flags included, as the command to re-run (REQ-change-131) |
| `check_project` | `root: &Path` | `SddCheckReport` | Full lifecycle integrity including archive terminal evidence (tests and rare callers; not the default CLI path) |
| `corrupt_archive_recovery_for_guidance` | `root, record` | `Option<String>` | For an archived record whose terminal evidence is `corrupt-history`, the restore step `ChangeSummary.next_action` and the handoff carry, for the text `Next:` line: `git restore --source=HEAD --staged --worktree -- <package>` when the package differs from `HEAD`, the same restore from the commit that archived it when the damage is committed, otherwise `specsync change status <id> --json` to find the failing evidence; each ends with `specsync change status <id>`, and every interpolated ID and path is shell-quoted. `None` otherwise. No digest (#880) |
| `classify_handoff` | `id, signals` | `HandoffSummary` | Pure classification of handoff readiness from `HandoffSignals`; the only source of the verdict, so text and JSON cannot disagree |
| `correct_interview_metadata` | `root, id, field, value, actor, reason` | `Result<CorrectionResult, String>` | Append a supported accepted-metadata correction and return the effective audited view |
| `correction_history` | `root, record` | `Result<Vec<CorrectionRecord>, String>` | Load validated append-only correction records for inspection clients |
| `create_change` | `root: &Path, request: CreateChangeRequest` | `Result<ChangeRecord, String>` | Create a sequential draft workspace and adaptive artifacts |
| `detect_verification_commands` | `root: &Path` | `Vec<String>` | Detect explicit fledge, Cargo, Bun, or Swift test commands |
| `effective_change_definition` | `root, record` | `Result<EffectiveChangeDefinition, String>` | Validate and project original metadata through its ordered correction history |
| `finalize_change` | `root, id` | `Result<PathBuf, String>` | Validate current verification/review evidence and transactionally produce the dated same-PR archive |
| `find_change_dir` | Resolves a change's workspace wherever it lives, active or archived — the single answer to where a change's artifacts are |
| `floor_sequence_ledger_to_committed` | `root: &Path` | `Result<Option<(u64, u64)>, String>` | Raise a working-tree sequence ledger to the committed high-water mark before staging, returning the previous and adopted values so the caller can disclose the raise, or `None` when the ledger is already at or above it |
| `sequence_ledger_freeze_next_action` | `root: &Path` | `Option<String>` | The remediation for a frozen change-sequence ledger, or `None`. Every status surface names it before any other next step, the upstream archive included (#908) |
| `handoff_summary` | `root, record` | `HandoffSummary` | Gather only the signals the record's state needs and classify them; an Archived record reads the same terminal-evidence verdict `ChangeSummary` carries, so text cannot call `safe` an archive JSON reports as `corrupt-history` (#880); the same verdict `ChangeSummary.handoff` carries |
| `lesson_fold_targets` | `root, id` | `Vec<String>` | Module context paths this change's lessons are folded into at archival; empty when the change is unreadable or owns no specs |
| `lifecycle_commit_scope` | `root, id` | `Result<LifecycleCommitScope, String>` | The one answer to which untracked paths a lifecycle commit for this change may stage: its workspace, its archive package, each affected spec's canonical file and companions, and the lifecycle ledgers — never its `affected_paths` prefixes; `Err` when the change cannot be loaded |
| `list_changes` | `root: &Path` | `Result<ChangeRoster, String>` | List active changes in stable ID order alongside the workspaces that could not be read, including a directory that holds a regular file but no `state.json`; a husk with no regular file is not a change; `Err` only when the changes directory itself is unreadable |
| `load_change` | `root: &Path, id: &str` | `Result<ChangeRecord, String>` | Load active or archived change state |
| `load_policy` | `root: &Path` | `Option<SddPolicy>` | Load `.specsync/sdd.json`; absence leaves existing projects unenforced |
| `module_context_path` | `root, module` | `String` | Where a module's accumulated lessons live, from the registry-aware canonical spec directory, shared by surfacing and folding so they cannot disagree |
| `configured_principles_file` | `root` | `Result<Option<String>, String>` | The configured principles file, or the error when `.specsync/sdd.json` cannot be read |
| `principles_file_is_present` | `root`, `path` | `Result<bool, String>` | Whether that path is a file inside the project. An absolute path or `..` is an error |
| `answer_command_hint` | `id: &str, question_id: &str, choices: &[String]` | `String` | The backticked `change answer` command shared by draft refusals and text/JSON status: multiple choices form a placeholder, one choice is literal, and scope questions retain their specific free-text placeholders (REQ-change-133) |
| `normalize_actor` | `value: &str, verb: &str` | `Result<String, String>` | Crate-private shared actor identity rule: trim padding, refuse empty-after-trim, control characters, U+2028/U+2029, and every format (Cf) or default-ignorable code point except ZWNJ and ZWJ, before any ledger write (#426) |
| `next_questions` | `record: &ChangeRecord` | `Vec<InterviewQuestion>` | Record-only unanswered interview questions. Does not ask about lessons or principles |
| `next_questions_for` | `root: &Path, record: &ChangeRecord` | `Vec<InterviewQuestion>` | Unanswered interview questions, including the draft-only constraints question when the rest of the interview is done and lessons or a principles file exist |
| `open_change_briefing` | `root: &Path, record: &ChangeRecord` | `OpenChangeBriefing` | Bounded lessons and principles for this change. Omits a scaffold-only context and never fails the caller |
| `open_tasks_block` | `record: &ChangeRecord` | `bool` | Whether an open task blocks the next verb: approved, implementing or verifying, or a workflow-v2 finalization stopped after acceptance (its workspace still active) |
| `open_tasks_next_step` | `root: &Path, record: &ChangeRecord` | `Option<String>` | The open tasks of the change's selected `tasks.md` by line and text, with how to close them, or `None` when every task is done. The one sentence status, ship-status and every refusal use (REQ-change-132) |
| `open_tasks_refusal` | `root, record, rerun: &str` | `Option<String>` | The refusal a verb gives while tasks are open: `tasks.md contains incomplete tasks: <open tasks>, then re-run `<rerun>``, or `None` when nothing is open (REQ-change-131) |
| `record_bootstrap_paths` | `root: &Path` | `Result<(), String>` | Record the protected SDD paths this bootstrap created in `.specsync/bootstrap.json`, so initialization's own output is not reported as uncovered meaningful delivery; editing a recorded file revokes its exemption |
| `record_scoped_review` | `root, id, reviewer` | `Result<ScopedReviewRecord, String>` | Record one implementation-scoped review bound to current governed inputs; the reviewer may be the definition approver |
| `record_scoped_review_with_verdict` | `root, id, reviewer, verdict` | `Result<ScopedReviewRecord, String>` | Record an explicit passing or blocking review; only a current passing verdict permits finalization |
| `record_scoped_review_with_relay` | `root, id, reviewer, verdict, relayed_by` | `Result<ScopedReviewRecord, String>` | Record a scoped review carrying an optional relayed decision whose `decided_by` must be the validated reviewer claim |
| `recorded_claims` | `root, record` | `Result<Vec<RecordedClaim>, String>` | Read-only projection of the effective definition approval (never one a send-back cancelled) and the latest scoped review, with any relayed decision; empty when neither exists, and, when a relay record cannot be read, an error naming `specsync change repair-relays <id>` for an active change or the `git checkout HEAD` recovery for an archived one |
| `relayed_decision` | `rerun, decided_by, words, where_, recorded_by` | `Result<Option<RelayedDecision>, String>` | Build the optional record from command flags: none given is `None`; some given is refused naming every missing flag and the full `rerun` command; a blank or over-4096-byte field is refused naming its flag |
| `repair_relayed_decisions` | `root, id` | `Result<RelayRepairReport, String>` | Repair every damaged `relayed_by` in an active change's `approvals.json`, `review-attempts.json` and `review.json`: put each back from the same record at `HEAD`, then from its twin (`review.json` and the last attempt), and otherwise remove only that relay; never removes an approval or attempt or changes a verdict, writes every file in one step, and writes nothing when nothing is damaged; refuses an archived change or a file that is not JSON, naming the `git checkout HEAD` recovery when one exists |
| `recorded_scoped_review_currency` | `root, record` | `Option<ScopedReviewCurrency>` | Classify a change's recorded scoped review against the tree on disk; `None` means no usable review record exists, which is a different question from currency |
| `reopen_change` | `root, id, actor, reason` | `Result<ReopenResult, String>` | Move stale accepted evidence to verifying and append an immutable supersession audit event |
| `ownership_preflight_blocker` | `root, record` | `Result<Option<(String, String)>, String>` | The ship-preflight blocker, and the recovery to name next, for production source in the change's delivery that no declared module owns; builds finalize's acceptance manifest read-only, so it names every input finalize would refuse (REQ-cmd-change-008, #986, #956) |
| `send_back_change` | `root, id, actor, reason` | `Result<SendBackResult, String>` | Move an approved, implementing or verifying change back to draft for re-scoping, append an audited send-back, and cancel the earlier definition approval without removing it |
| `start_implementation` | `root, id` | `Result<ChangeRecord, String>` | Enter implementation after approval and conflict validation |
| `summarize_change` | `root, record` | `ChangeSummary` | Project gate health, correction health, and next action using the shared verification-freshness predicate |
| `summarize_change_with_strict` | `root, record, explicit_strict` | `ChangeSummary` | Project the same status plus the exact scoped command the next pass records as evidence; `--strict` only when requested |
| `archived_provisional_coverage` | `root, record` | `Result<Vec<ProvisionalCoverageSummary>, String>` | Read the archived input paths and show each covering change’s current state. Warn with `change reopen` when the recorded change loses its approved scope or permanent succession leaves any signed owner uncovered. Return an advisory diagnostic for a present invalid receipt and an empty list for other changes (#657) |
| `verify_change` | `root, id` | `Result<VerificationRecord, String>` | Compare this change's specs to code in-process and record commit/contract evidence |
| `verify_change_with_strict` | `root, id, strict` | `Result<VerificationRecord, String>` | The same spec↔code pass with warnings failing as they do under `specsync check --strict` |
| `verification_ignored_paths_for_display` | `root: &Path` | `Vec<String>` | The validated, sorted `.specsync/sdd.json` `verification_ignored_paths` list for disclosure; empty when it is absent, empty or invalid |
| `verification_ignored_paths_refusal` | `root: &Path, record: Option<&ChangeRecord>` | `Option<String>` | The refusal an invalid list, or an entry overlapping the given change's declared `affected_paths`, causes in every lifecycle verb; `None` when nothing refuses |
| `lost_requirements_refusal` | `root: &Path, record: &ChangeRecord` | `Option<String>` | The refusal REQ-change-169 gives a change on a branch that lost a canonical requirement no approved `## REMOVED` delta names, for `change ship-status` (REQ-cmd-change-042); `None` when nothing is lost, every loss is accounted for, or there is no reference to compare with |
| `project_lost_requirements` | `root: &Path, retry: &str` | `Result<Option<String>, String>` | Compare the managed branch with its local default-branch merge base without a change record. Return a skipped-history notice or the shared requirement-loss refusal (REQ-change-archived-requirement-loss-001). |
| `sdd_enabled_here_or_at_comparison_base` | `root: &Path` | `bool` | Whether SDD governs this branch for the comparison strict check shares with audit: enabled in the working tree, or at the trusted comparison base `change audit` reads the policy from. A base policy that cannot be read answers `false`. |
| `record_ship_lost_requirements_refusal` | `root: &Path, id: &str, refusal: &str` | `Result<(), String>` | Recheck the selected `change ship` preflight refusal under the lifecycle lock and append it if it still applies to an active workspace. Return any evidence write failure to the command. |
| `correction_ledger_refusal` | `root: &Path, ledger_text: &str` | `String` | The text a failed correction-ledger read gives (`ledger_text`), or, in a shallow clone, REQ-change-173's refusal naming `git fetch --unshallow origin` (REQ-cmd-change-044) |
| `upstream_archive_of` | `root: &Path, record: &ChangeRecord` | `Option<UpstreamArchive>` | The remote default's archive of an unarchived record when `HEAD` does not contain it; review and finalize refuse it and status never reports it `safe` (REQ-change-129). Checks every unarchived state with a targeted lookup of the remote default's archive directory, never the full archive index. `None` with no remote default, or for an archive already in `HEAD` (reopen); once a remote default resolves, a failed or truncated listing or batched read, an archived `state.json` with no readable `id`, or a failed addition or ancestry lookup for a matching package, is `CannotTell`, never `None` (REQ-change-142). The archive root is passed as `:(top,literal)` (#962) |
| `upstream_archive_message` | `id: &str, upstream: &UpstreamArchive` | `String` | The single sentence review, finalize, status and ship-status print. `Archived`: the reference, the archive commit, the unarchived copy and the recovery: rebase onto that reference dropping the commit that added the copy. `CannotTell`: the reference, that the tool cannot tell, and how to find out: `git fetch --refetch origin` (which repairs a missing object even when the reference has not moved), `git remote set-head origin --auto` (which repairs a dangling remote default), then `specsync --root '<project-root>' change status -- '<id>'`, which retains the selected project and reruns this lookup and either clears the refusal or names the archive and the rebase; the root and id are separate shell-quoted words |
| `write_default_policy` | `root: &Path, verification_commands: Vec<String>` | `Result<(), String>` | Write new-project/adoption policy without overwriting existing policy |
| `bounded_failure_output` | `findings: &[String]` | `Option<String>` | Crate-private bound of failed-command findings to the last 4 KiB for `CommandEvidence.output`; `None` when there is nothing to record (#640) |

**Exported Methods**

| Method | Description |
|--------|-------------|
| `as_str` | Return the stable serialized name for a change state, kind, or correction field |
| `parse` | Parse user-facing change-kind, artifact, or supported correction-field names into typed values |
| `file_name` | Resolve an adaptive artifact to its safe Markdown filename |
| `is_clean` | Return true when a ledger backfill recorded no per-change failures |
| `is_degraded` | Return true when at least one workspace could not be read, so no caller may draw a conclusion from a missing record |
| `LostRequirementsWarm` | Guard + default-branch facts pre-spawned at command start and joined at the lost-req consumption point; a failed spawn or panicked fetch re-fetches inline, so the decision is exactly the sequential version's |
| `spawn` | Start the lost-req guard + facts fetch on a named background thread; `None` when the thread cannot start |
| `project_lost_requirements_warm` | `project_lost_requirements` consuming a warm fetch: joined guard decides `Ok(None)`, joined facts feed the comparison |
| `warm_history_fragment_reads` | Prefetch each spec's `history/` fragment contents and listings into the run's in-flight memos so the validation scan's reads are memo hits; refusals and absences are never memoised, so scan answers cannot differ |

Acceptance Criteria

- Nested lifecycle commands still fail once with the established deterministic contextual error.
- The process marker and diagnostic helper remain private binary implementation details.
- Correction inspection exposes typed portable records without exposing mutable ledger internals.
- Acceptance-owner corrections expose only immutable audit fields and never mutable internal ledgers.

| `enable_historical_reconciliation` | Request definition-bound unproven historical receipt reconciliation; require fresh approval and closing gates |
| `HistoricalReceiptWitnessV1` | Immutable predecessor identity, package digest and frozen manifest digest |
| `HistoricalReconciliationEvidenceV1` | Explicit unproven status, immutable base anchor and sorted exact receipt witnesses |
