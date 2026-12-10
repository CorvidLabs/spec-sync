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
| REQ-cmd-change-046 | `a_check_refusal_names_its_own_flags` includes `--allow-loss` in the command the invocation names. |

## Full suite

Receipt pending the build-stage run. The line recorded will be the raw `cargo test` summary, its exit code, and the commit SHA the suite ran against.
