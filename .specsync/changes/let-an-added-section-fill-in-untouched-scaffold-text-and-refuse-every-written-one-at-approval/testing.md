---
change: let-an-added-section-fill-in-untouched-scaffold-text-and-refuse-every-written-one-at-approval
artifact: testing
---

# Testing

## Requirement evidence

| Requirement | Evidence |
|---|---|
| REQ-change-added-over-scaffold-001 | `src/change_tests/added_section_over_scaffold.rs`. Four of its first five tests failed on main at 42016d23 and pass with the fix; the fifth guards what must not change. The send-back test was added with the fix. |
| REQ-generator-scaffold-text-001 | `every_built_in_template_section_is_recognized_as_scaffold_text` and `one_edited_word_is_not_scaffold_text` in `src/generator.rs`. |
