# Lesson bundle: close-the-five-open-loss-guard-review-notes

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Close the five open loss-guard review notes
- **Kind**: BugFix
- **Specs**: change
- **Paths**: src/change/normative_loss.rs, src/change_tests/normative_loss.rs, specs/change/requirements.md
- **Acceptance**: Splitting one SHALL sentence across two list items is refused. A dropped 1) bullet, a dropped tab bullet, and a dropped bullet under a heading with closing hashes are refused. A quoted SHALL sentence may drop the note that follows it.

## Evidence

- Verification commit: `4324d272fde835b8b3efbee577be7fd5e4bd3568`
- Base commit: `bf97e121201b643013410f1bb1a42e5d8bc67b5c`
- Verified by: `specsync check --spec change`

## From the change's context.md

# Context

Five review notes left holes in the loss guard. Two list items were one sentence. A parenthesis bullet, a tab after a marker, and closing hashes on the acceptance heading were ignored. A period before a closing quote did not end the sentence, so a following note looked normative.

## From the change's testing.md

# Testing

## Requirement evidence

| Requirement | Evidence |
|---|---|
| REQ-change-normative-loss-001 | `two_list_items_do_not_keep_one_shall_sentence`, `a_parenthesis_bullet_a_tab_bullet_and_a_closed_heading_are_kept`, and `a_closing_quote_ends_the_sentence_so_the_note_may_go` passed. `cargo clippy --all-targets -- -D warnings` exited 0. |

## Where these lessons go

- `specs/change/change.3md`
