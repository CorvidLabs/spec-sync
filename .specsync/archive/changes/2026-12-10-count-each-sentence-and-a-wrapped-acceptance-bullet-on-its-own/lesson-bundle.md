# Lesson bundle: count-each-sentence-and-a-wrapped-acceptance-bullet-on-its-own

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Count each sentence and a wrapped acceptance bullet on its own
- **Kind**: BugFix
- **Specs**: change
- **Paths**: src/change/normative_loss.rs, src/change_tests/normative_loss.rs, specs/change/requirements.md
- **Acceptance**: A heading written Acceptance Criteria: still protects its bullets, including a wrapped continuation. A SHALL sentence is kept only when its words survive inside one sentence or one bullet. A decimal and a non-ASCII word stay part of that sentence. An already-applied shortening whose approved base differs is refused until the digest is given.

## Evidence

- Verification commit: `cb63dc6b13a59cdacf63e878f3d09b15b166da44`
- Base commit: `aef76a69eed0488e06383410c9a79c82a5c32cb2`
- Verified by: `specsync check --spec change`

## From the change's context.md

# Context

The first guard compared words across the whole new block and only recognized the exact heading `Acceptance Criteria`. Tob writes `Acceptance Criteria:` and wraps bullets. A dropped `SHALL NOT` could be rebuilt from a later sentence. This change compares each sentence and each bullet on its own, keeps a wrapped continuation with its bullet, and treats a decimal or a short abbreviation as not ending the sentence.

## From the change's testing.md

# Testing

## Requirement evidence

| Requirement | Evidence |
|---|---|
| REQ-change-normative-loss-001 | `a_colon_heading_and_a_wrapped_bullet_still_count`, `a_dropped_shall_is_not_kept_by_words_from_another_sentence`, `a_unicode_word_and_a_decimal_stay_inside_the_sentence`, and `an_already_applied_shortening_is_refused_without_the_digest` passed. The earlier loss tests still passed. |

## Where these lessons go

- `specs/change/change.3md`
