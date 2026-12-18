---
change: refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion
artifact: requirements
---

# Requirements

The normative text is the three added requirements in the deltas:

- `REQ-change-normative-loss-001` is the refusal, the hatch, and the composition with the changed-since-approval guard.
- `REQ-cli-args-028` is the `--allow-loss` argument.
- `REQ-cmd-change-047` is passing that argument through to the check invocation. Main already owns `REQ-cmd-change-046` for the archive-order ship-status rule.

Cargo.toml version stays at the value on `origin/main`.
