---
change: let-an-added-section-fill-in-untouched-scaffold-text-and-refuse-every-written-one-at-approval
artifact: delta
module: change
---

## ADDED

### REQUIREMENT REQ-change-added-over-scaffold-001

An ADDED spec section whose heading already exists SHALL replace the section when it still holds only the text the scaffold wrote there, or nothing. An ADDED item whose block holds any other text that differs from the declared body SHALL be refused. `change approve`, its dry run and materialization SHALL name every such block in one refusal and write nothing.

Acceptance Criteria

- On a freshly scaffolded module, ADDED `Purpose`, `Public API` and `Invariants` sections are approved and written, each once, and the sections the delta does not name keep their text.
- A second check changes nothing.
- Two sections a person edited are both named by one refusal of `change approve`, and no approval is recorded.
- Two sections edited after approval are both named by one refusal of `change check`, and the spec is unchanged.
- An ADDED requirement whose id exists with other text is refused even when that text is template text.
- A change sent back after it filled in a section, whose new scope drops the section, is told to restore the template text.
