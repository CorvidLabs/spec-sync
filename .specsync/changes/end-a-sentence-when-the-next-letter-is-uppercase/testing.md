---
change: end-a-sentence-when-the-next-letter-is-uppercase
artifact: testing
---

# Testing

## Requirement evidence

| Requirement | Evidence |
|---|---|
| REQ-change-normative-loss-001 | `a_short_word_before_a_period_does_not_hide_a_dropped_shall_not` passed. `a_unicode_word_and_a_decimal_stay_inside_the_sentence` still passed. `cargo clippy --all-targets -- -D warnings` exited 0. |
