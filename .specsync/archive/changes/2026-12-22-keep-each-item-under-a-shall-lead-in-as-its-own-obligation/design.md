---
change: keep-each-item-under-a-shall-lead-in-as-its-own-obligation
artifact: design
---

# Design

Today `break_before_list_items` writes `.` before every list line, so a lead-in and its items become separate
sentences and only the lead-in is compared.

Replace that text edit with a walk over lines in `src/change/normative_loss.rs`, used for both the canonical block and
the block about to be written:

- Paragraph text and each list item are split into sentences by the existing boundary rule.
- If the last sentence before a list contains SHALL and has no closing mark, it is the lead-in. Each sentence of each
  item is compared as `lead-in + item sentence`, for example `The tool SHALL refuse when: the file is missing`.
- An item that contains SHALL is compared alone. Joining it to the lead-in would let words from two sentences hide a
  dropped `SHALL NOT`, the trick earlier reviews closed.
- Nesting is tracked by indentation, so an open item can be the lead-in of the list under it.
- A heading, including `Acceptance Criteria`, clears the lead-in.

This also removes the stray `.` that refusals quote after a colon.

`REQ-cmd-change-052` restores the `--allow-loss` command requirement word for word; its code is already on this branch.
