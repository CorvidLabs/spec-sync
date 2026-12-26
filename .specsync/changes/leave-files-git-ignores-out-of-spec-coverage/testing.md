---
change: leave-files-git-ignores-out-of-spec-coverage
artifact: testing
---

# Testing

## Requirement evidence

| Requirement | Evidence |
|---|---|
| REQ-validator-ignored-sources-001 | `coverage_leaves_out_files_git_ignores`, `coverage_counts_new_files_and_tracked_files_an_ignore_rule_matches` and `coverage_measures_an_ignored_path_the_project_names` in `src/validator/tests.rs`. Each fails with the ignore lookup switched off. |
| REQ-git-utils-ignored-paths-001 | `coverage_reads_ignore_rules_from_a_project_below_the_repository_root` in `src/validator/tests.rs`. |
