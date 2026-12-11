# Lesson bundle: end-a-sentence-when-the-next-letter-is-uppercase

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: End a sentence when the next letter is uppercase
- **Kind**: BugFix
- **Specs**: change
- **Paths**: src/change/normative_loss.rs, src/change_tests/normative_loss.rs, specs/change/requirements.md
- **Acceptance**: Changing The tool SHALL NOT write the file. into The tool SHALL write to it. Dry-run SHALL NOT write the file. is refused. A decimal such as 2.0 still stays inside one sentence.

## Evidence

- Verification commit: `38340ef139c51d2c6632bdba3defd632787d5b19`
- Base commit: `ba5333bb0f9333d90a6d425b82b54208f3c95163`
- Verified by: `specsync check --spec change`

## From the change's context.md

# Context

Treating every one- or two-letter word as not ending a sentence let `to it.` swallow the next sentence, so a dropped `SHALL NOT` was rebuilt from `Dry-run SHALL NOT`. A period now ends a sentence only at the end of the text or when the next letter is uppercase. `2.0` and `e.g. the` still continue.

## From the change's testing.md

# Testing

## Requirement evidence

| Requirement | Evidence |
|---|---|
| REQ-change-normative-loss-001 | `a_short_word_before_a_period_does_not_hide_a_dropped_shall_not` passed. `a_unicode_word_and_a_decimal_stay_inside_the_sentence` still passed. `cargo clippy --all-targets -- -D warnings` exited 0. |

## Where these lessons go

- `specs/change/change.3md`
