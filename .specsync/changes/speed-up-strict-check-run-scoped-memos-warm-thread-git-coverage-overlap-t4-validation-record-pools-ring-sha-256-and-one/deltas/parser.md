---
change: speed-up-strict-check-run-scoped-memos-warm-thread-git-coverage-overlap-t4-validation-record-pools-ring-sha-256-and-one
artifact: delta
module: parser
---

## MODIFIED

### SPEC SECTION Purpose

Parses spec markdown files — extracts supported frontmatter into structured data, extracts
backtick-quoted symbol names from Public API tables, and checks for required markdown sections.
The compatibility `parse_frontmatter` path retains its line-oriented supported-subset parser.
Security-sensitive GitHub issue discovery uses a separate maintained `serde-saphyr` real-YAML
parser that validates top-level issue-reference fields and rejects ambiguous or malformed YAML.

This module also owns the repository's single frontmatter stripper, `strip_frontmatter`. Both
readers accept CRLF themselves, because there is no caller-side normalization convention to lean
on: the delimiter-recognition rule lives here once rather than in every module that reads a
Markdown file.
