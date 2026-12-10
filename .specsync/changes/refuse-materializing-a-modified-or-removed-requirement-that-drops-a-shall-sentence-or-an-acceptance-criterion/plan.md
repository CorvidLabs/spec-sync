---
change: refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion
artifact: plan
---

# Plan

## Approach

Add one comparison, `ensure_normative_text_kept`, and call it immediately after `ensure_approved_delta_bases_current` on the check path, the acceptance path, and the audit chain. The base-digest refusal stays first. The new comparison reads SHALL sentences and acceptance-criterion bullets, folds CRLF, and treats a sentence as kept when its text still occurs in the new block. `--allow-loss` matches the effective definition approval digest, or a prefix of at least 12 hex characters.

## Out of scope

No version bump. No edit to modules other than `change`, `cli_args` and `cmd_change`, and those two only to accept and forward the flag. No site rewrite. No push and no pull request. Non-normative prose that is not a SHALL sentence or an acceptance-criterion bullet can still be dropped by a `## MODIFIED` body.

## Steps

1. Approve this definition.
2. Add the comparison and the flag, with unit tests for loss, the hatch, additions, reorder, removal, and the base-digest composition.
3. Run the full unfiltered `cargo test` and record its summary line, exit code and commit SHA in `testing.md`.
4. `change check --commit`. Stop before review and ship.

## Risks

A sentence extended by new words still contains the old sentence, so that edit is kept. A reworded SHALL sentence is a loss and needs the hatch. Existing tests that successfully remove a requirement must pass the digest. A spec-section removal with no SHALL sentence and no acceptance-criterion bullet stays allowed.

## Constraints consulted

A `## MODIFIED` block is the whole new text of that block. The approved-base guard refuses only when the canonical block changed after approval. CRLF is not wording; a bare carriage return is.
