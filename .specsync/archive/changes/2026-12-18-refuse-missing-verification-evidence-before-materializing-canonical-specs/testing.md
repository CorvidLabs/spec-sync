---
change: refuse-missing-verification-evidence-before-materializing-canonical-specs
artifact: testing
---

# Testing

Regression tests added for #1180:
- `change::tests::change_check_refusing_missing_requirement_evidence_leaves_tree_unmaterialized` (`src/change_tests/semantic_application_resolves_registry_backed_canonical_paths.rs`)
- `change::tests::change_check_refusing_missing_semantic_acceptance_evidence_leaves_tree_unmaterialized` (`src/change_tests/semantic_application_resolves_registry_backed_canonical_paths.rs`)
- `commands::change::tests::check_commit_refusing_missing_requirement_evidence_leaves_tree_unmaterialized` (`src/commands/change.rs`)

Verification commands run:
- `cargo fmt --check` — clean
- `cargo clippy --bin specsync -- -D warnings` — 0 warnings
- `GIT_CONFIG_GLOBAL=/dev/null cargo test --bin specsync commands::change::` — 69 passed, 0 failed
- `GIT_CONFIG_GLOBAL=/dev/null cargo test --bin specsync change::tests::` — 1105 passed, 0 failed, 2 ignored
- `cargo run --quiet -- check --strict --require-coverage 100 --force` — 62/62 specs passed, 100% file & LOC coverage
