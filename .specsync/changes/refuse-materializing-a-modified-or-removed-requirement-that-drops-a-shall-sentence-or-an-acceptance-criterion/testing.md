---
change: refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion
artifact: testing
---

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
