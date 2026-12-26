---
change: keep-a-requirement-s-own-headings-inside-its-block-so-repeated-checks-write-its-criteria-once
artifact: delta
module: change
---

## ADDED

### REQUIREMENT REQ-change-declared-heading-block-001

A heading that a delta item's own body declares at the target level or shallower SHALL belong to that item's canonical block and SHALL NOT end it. A heading the body does not declare, and every requirement heading, SHALL end the block. Materialization, validation, the approval-time base, the normative-text guard, send-back and the rebase proposal SHALL read the same block.

Acceptance Criteria

- Checking a change again after its requirement with a `### Acceptance Criteria` heading was written changes nothing.
- An ADDED requirement of that shape converges on a second check instead of being refused as an existing block.
- Copies of the heading and its criteria that an earlier check left behind are written back as one.
- A `### Notes` section below such a requirement is kept byte for byte.
- A heading inside a code fence of the body declares nothing.
- A change an earlier SpecSync approved goes on without another approval, before it is written and with the copies that version left behind; an edit among those copies is still refused.
- An edit to the criteria alone changes the block's recorded base, and a rebase onto it keeps the criteria once.
