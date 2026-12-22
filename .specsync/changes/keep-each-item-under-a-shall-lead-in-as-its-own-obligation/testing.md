---
change: keep-each-item-under-a-shall-lead-in-as-its-own-obligation
artifact: testing
---

# Testing

| Requirement | Evidence |
|---|---|
| REQ-change-normative-loss-001 | `src/change_tests/normative_loss.rs`: `dropping_an_item_under_a_shall_lead_in_is_refused` (failed before the fix), `a_dropped_list_item_is_quoted_with_its_lead_in`, `a_dropped_nested_list_item_is_refused`, `list_items_reordered_added_or_moved_into_prose_are_written`, `an_item_with_its_own_shall_does_not_borrow_the_lead_in`, `a_lead_in_reaches_only_its_own_list`, and every earlier loss-guard test |
| REQ-cmd-change-052 | `change_check_accepts_allow_loss` and the invocation tests in `src/commands/change.rs` |

The full suite passed: 4,245 of 4,245 tests, with 2 skipped. Clippy, formatting and strict specs pass.
