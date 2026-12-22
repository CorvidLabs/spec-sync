---
change: close-the-five-open-loss-guard-review-notes
artifact: testing
---

# Testing

## Requirement evidence

| Requirement | Evidence |
|---|---|
| REQ-change-normative-loss-001 | `two_list_items_do_not_keep_one_shall_sentence`, `a_parenthesis_bullet_a_tab_bullet_and_a_closed_heading_are_kept`, and `a_closing_quote_ends_the_sentence_so_the_note_may_go` passed. `cargo clippy --all-targets -- -D warnings` exited 0. |
