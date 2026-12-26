---
change: let-an-added-section-fill-in-untouched-scaffold-text-and-refuse-every-written-one-at-approval
artifact: design
---

# Design

The generator owns the answer to "is this section still what we wrote?", because it holds the templates.
`is_scaffold_section(section, body)` compares the whole trimmed body with the text each built-in template has under that
heading. The export table `populate_public_api_table` puts in front is the tool's own while every row keeps its
placeholder description. An empty section also counts. One edited word makes it somebody's text.

`apply_markdown_block` replaces such a section for an ADDED item and refuses any other existing block, as before.
Requirements are never treated as template text.

`refuse_added_block_collisions` runs in the `deltas` step of `change approve` and its dry run, over every module, and
materialization asks the same question again before it applies anything, because the tree can change after approval. Both
name every collision at once.

Send-back records the template text a section had, and tells a re-scoped change that dropped the section to put that text
back rather than take a required section out.

## Considered instead

- The looser `section_has_content` check that validation uses: it also calls `N/A`, `TBD` and a header-only table empty,
  and a person may have typed those.
- Steering the delta to `## MODIFIED` at `change new`: no longer needed once the ADDED form works.

## Limits

- A section from a project's own `_template.spec.md`, or from `import` or the wizard, is not recognized. It is refused, but
  now at approval and all at once.
- An approval that would have failed at the check now fails earlier.
