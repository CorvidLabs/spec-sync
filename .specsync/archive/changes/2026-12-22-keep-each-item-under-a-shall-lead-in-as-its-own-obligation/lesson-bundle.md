# Lesson bundle: keep-each-item-under-a-shall-lead-in-as-its-own-obligation

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Keep each item under a SHALL lead-in as its own obligation
- **Kind**: BugFix
- **Specs**: change, cmd_change
- **Paths**: src/change/normative_loss.rs, src/change_tests/normative_loss.rs, src/change/sdd_version.rs, src/commands/change.rs, specs/change/, specs/cmd_change/, changelog.d/
- **Acceptance**: Dropping a list item under a SHALL lead-in is refused, and the refusal quotes the lead-in with that item.
- **Acceptance**: The nine existing loss-guard refusals and permissions behave as before, and every existing test passes.
- **Acceptance**: REQ-cmd-change-047 keeps its meaning from main, and the --allow-loss command requirement is REQ-cmd-change-052.

## Evidence

- Verification commit: `e6c42843297c0e8399dcee9b5efa5057fd2206e9`
- Base commit: `28a6705449d4e89362de9939b788f2e21e7b05e6`
- Verified by: `specsync check --spec change --spec cmd_change`

## From the change's context.md

# Context

Follow-up to PR #1171. corvid-agent's review of 312fd9af found that dropping an item from a list under
`The tool SHALL refuse when:` is written without a refusal; bf97e121 refused it. Reproduced on this branch after
merging main at d00f4913, where the reviewer's own test fails.

The merge also met an ID collision: main and this branch both added REQ-cmd-change-047. Main's stays.

## Status

The fix is written and tested. Leif reviews before it is pushed.

## From the change's design.md

# Design

Today `break_before_list_items` writes `.` before every list line, so a lead-in and its items become separate
sentences and only the lead-in is compared.

Replace that text edit with a walk over lines in `src/change/normative_loss.rs`, used for both the canonical block and
the block about to be written:

- Paragraph text and each list item are split into sentences by the existing boundary rule.
- If the last sentence before a list contains SHALL and has no closing mark, it is the lead-in. Each sentence of each
  item is compared as `lead-in + item sentence`, for example `The tool SHALL refuse when: the file is missing`.
- An item that contains SHALL is compared alone. Joining it to the lead-in would let words from two sentences hide a
  dropped `SHALL NOT`, the trick earlier reviews closed.
- Nesting is tracked by indentation, so an open item can be the lead-in of the list under it.
- A heading, including `Acceptance Criteria`, clears the lead-in.

This also removes the stray `.` that refusals quote after a colon.

`REQ-cmd-change-052` restores the `--allow-loss` command requirement word for word; its code is already on this branch.

## From the change's testing.md

# Testing

## Requirement evidence

| Requirement | Evidence |
|---|---|
| REQ-change-normative-loss-001 | `src/change_tests/normative_loss.rs`: `dropping_an_item_under_a_shall_lead_in_is_refused` (failed before the fix), `a_dropped_list_item_is_quoted_with_its_lead_in`, `a_dropped_nested_list_item_is_refused`, `list_items_reordered_added_or_moved_into_prose_are_written`, `an_item_with_its_own_shall_does_not_borrow_the_lead_in`, `a_lead_in_reaches_only_its_own_list`, and every earlier loss-guard test |
| REQ-cmd-change-052 | `check_commit_passes_the_allow_loss_digest_to_both_checks` (refused without the digest, committed with it), `a_check_refusal_names_its_own_flags` (the re-run command) and `change_check_accepts_allow_loss` |

The full suite passed before main 6.6.0 was merged in and before `check_commit_passes_the_allow_loss_digest_to_both_checks` was added: 4,245 of 4,245 tests, with 2 skipped. That test and the loss-guard tests were run again afterwards. Clippy, formatting and strict specs pass.

## Where these lessons go

- `specs/change/change.3md`
- `specs/cmd_change/cmd_change.3md`
