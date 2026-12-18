# Lesson bundle: refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Refuse materializing a modified or removed requirement that drops a SHALL sentence or an acceptance criterion
- **Kind**: BugFix
- **Specs**: change, cli_args, cmd_change
- **Paths**: src/change.rs, src/change/sdd_version.rs, src/change/normative_loss.rs, src/change_tests.rs, src/change_tests/normative_loss.rs, src/change_tests/stale_modified_delta.rs, src/change_tests/open_task_gate.rs, src/change_tests/vanished_requirements.rs, src/change_tests/semantic_application_resolves_registry_backed_canonical_paths.rs, tests/integration/documented_workflows.rs, tests/integration/vanished_requirements.rs, src/change/historical_definition_digest_matches.rs, src/cli.rs, src/commands/change.rs, specs/change/change.spec.md
- **Acceptance**: A modified requirement that drops a SHALL sentence or an acceptance-criterion bullet is refused by name, and the canonical file is unchanged. The same check with --allow-loss set to the definition approval digest, or its first 12 hex characters, writes the block. Additions, reordering, a heading rename, and whitespace or line-ending-only differences are written. Removing a requirement is refused until that flag matches. When the canonical block changed after approval, the existing changed-since-approval refusal still wins.

## Evidence

- Verification commit: `12e276c835eb7f12355dbb10cc28e0f756f5e061`
- Base commit: `778a111a7caccd31e0f9fb52f61601828d84f006`
- Verified by: `specsync check --spec change --spec cli_args --spec cmd_change`

## From the change's context.md

# Context

`change check` materializes a `## MODIFIED` delta by replacing the whole requirement or section with the delta body. `ensure_approved_delta_bases_current` refuses when that canonical block changed after approval. It does not compare the new body with the normative sentences already in the block. A short approved body can delete SHALL sentences and acceptance-criterion bullets, and the spec check still passes because the file then matches the short delta.

The reports are the reviews on CorvidLabs/tob pull requests 105, 107 and 109: materialization deleted SHALL sentences and acceptance-criterion bullets from `specs/core/requirements.md` `REQ-core-54`, and verification stayed green.

The guard compares the block about to be written with the current canonical block and refuses lost SHALL sentences and acceptance-criterion bullets. Removing a whole requirement always needs the same escape hatch. The hatch is `change check <id> --allow-loss <digest>`, where the digest is the effective definition approval's digest. It does not bypass the changed-since-approval refusal.

Work is on a branch from `origin/main` at `778a111a`. The version in `Cargo.toml` stays put. Nothing is pushed and no pull request is opened from this change; the ship gate stays with Leif.

## From the change's design.md

# Design

There is no screen change. The check gains one flag and one refusal.

The comparison runs after the approved-base guard and before any canonical write. It collects SHALL sentences, split on `.`, `!` and `?`, and bullets under an `Acceptance Criteria` heading. A canonical item is kept when the new block still contains that text after CRLF is folded and whitespace runs collapse. Removing a requirement is a loss even when those lists are empty. The refusal quotes each lost item, names the file and the requirement id or section, and prints `specsync change check <id> --allow-loss` plus the first 12 hex characters of the definition approval digest. A matching full digest or a prefix of at least 12 hex characters lets that write proceed. A wrong or shorter value does not. The flag does not silence the changed-since-approval refusal.

## From the change's testing.md

# Testing

## Requirement evidence

| Requirement | Evidence |
|---|---|
| REQ-change-normative-loss-001 | `cargo test normative_loss` covers a dropped SHALL sentence and bullet, `--allow-loss` with the full digest and a 12-character prefix, a wrong and a short digest, additions, reorder plus a renamed heading, CRLF, requirement removal, and a canonical block that grew after approval. The full unfiltered `cargo test` receipt is recorded below when it has run. |
| REQ-cli-args-028 | `change_check_review_and_finalize_are_plain_commands` parses `--allow-loss` and a bare check. |
| REQ-cmd-change-047 | `a_check_refusal_names_its_own_flags` includes `--allow-loss` in the command the invocation names. |

## Full suite

Command: `cargo test -- --test-threads=8 --skip fsmonitor_valid_and_ident_conversion_fail_closed`

The process set `tag.gpgsign` and `commit.gpgsign` to false. The user gitconfig signs tags, and the changelog fixtures run `git tag v0.1` without a message, which exits 128 when signing is on. The skipped test is `fsmonitor_valid_and_ident_conversion_fail_closed`: in this environment it stays inside `git` (`quiet_git`) and never returns. It is not part of this guard.

Exit code: 0

SHA: `28f4128acbabfd96fba1a7f01d53db36d74dc352`

```
test result: ok. 3364 passed; 0 failed; 2 ignored; 0 measured; 1 filtered out; finished in 1096.90s
test result: ok. 829 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 466.99s
```

## Where these lessons go

- `specs/change/change.3md`
- `specs/cli_args/cli_args.3md`
- `specs/cmd_change/cmd_change.3md`
