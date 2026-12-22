---
change: end-a-sentence-at-whitespace-after-a-period
artifact: testing
---

# Testing

## Requirement evidence

| Requirement | Evidence |
|---|---|
| REQ-change-normative-loss-001 | `a_backtick_or_a_lowercase_letter_does_not_hide_a_dropped_shall_not` passed for both sentences. `a_unicode_word_and_a_decimal_stay_inside_the_sentence` and `a_short_word_before_a_period_does_not_hide_a_dropped_shall_not` still passed. `cargo clippy --all-targets -- -D warnings` exited 0. |
