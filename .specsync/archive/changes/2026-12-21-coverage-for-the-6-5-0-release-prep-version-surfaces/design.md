---
change: coverage-for-the-6-5-0-release-prep-version-surfaces
artifact: design
---

# Design

Single-mechanism change: string-level version propagation across the surfaces
the candidate validator checks (README, site docs/examples, CI/Trust
workflows, package metadata, changelog links, validator fixtures). The
validator is the source of truth for completeness; it runs 67/67 OK at this
HEAD. No code paths touched.
