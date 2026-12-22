# Lesson bundle: end-a-sentence-at-whitespace-after-a-period

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: End a sentence at whitespace after a period
- **Kind**: BugFix
- **Specs**: change
- **Paths**: src/change/normative_loss.rs, src/change_tests/normative_loss.rs, specs/change/requirements.md
- **Acceptance**: A dropped SHALL NOT is refused when the next sentence starts with a backtick or a lowercase letter. A decimal such as 2.0 still stays inside one sentence.

## Evidence

- Verification commit: `3a3f05c47b911693047640a983da39e8b1274ed8`
- Base commit: `6e1df1daf7a9896c56902a3fe55fce33401da80b`
- Verified by: `specsync check --spec change`

## From the change's context.md

# Context

Ending a sentence only when the next letter is uppercase let a backtick or a lowercase word swallow the next sentence, so a dropped SHALL NOT was rebuilt. A period now ends a sentence when it ends the text or is followed by whitespace. A decimal such as 2.0 stays one sentence because it has no space.

## From the change's testing.md

# Testing

## Requirement evidence

| Requirement | Evidence |
|---|---|
| REQ-change-normative-loss-001 | `a_backtick_or_a_lowercase_letter_does_not_hide_a_dropped_shall_not` passed for both sentences. `a_unicode_word_and_a_decimal_stay_inside_the_sentence` and `a_short_word_before_a_period_does_not_hide_a_dropped_shall_not` still passed. `cargo clippy --all-targets -- -D warnings` exited 0. |

## Where these lessons go

- `specs/change/change.3md`
