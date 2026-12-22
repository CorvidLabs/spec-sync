---
title: "Architecture"
section: "Reference"
order: 4
---

How SpecSync keeps its validation and SDD lifecycle deterministic, portable, and usable by both humans and coding agents.

## System shape

SpecSync is a single Rust binary with five cooperating layers:

```text
CLI / MCP / agent skills
        ↓
SDD change lifecycle and canonical spec model
        ↓
structural, API, dependency, and schema validation
        ↓
language-specific regex or tree-sitter extraction
        ↓
Git, filesystem, registry, and GitHub adapters
```

The CLI is the source of truth. Editor extensions, GitHub Actions, MCP clients, and native agent skills invoke the same commands and receive the same results.

## Source layout

| Area | Responsibility |
|---|---|
| `main.rs`, `cli.rs`, `output.rs` | Command parsing, dispatch, enforcement, and output formats |
| `change.rs`, `change/` | Verified SDD interviews, approvals, deltas, evidence, acceptance, history fragments, and archival |
| `parser.rs`, `validator.rs` | Spec structure, Public API tables, coverage, and canonical checks |
| `deps.rs` | Source import discovery and dependency graph validation |
| `exports/` | Language detection and public-symbol extraction |
| `schema.rs` | SQL table and column drift validation |
| `config.rs`, `types.rs` | Canonical TOML configuration and shared data models |
| `generator.rs`, `commands/` | Scaffolding and command implementations |
| `hash_cache.rs`, `watch.rs` | Incremental validation and filesystem watching |
| `merge.rs`, `merge_driver.rs` | Spec conflict repair and the Git merge driver |
| `registry.rs`, `importer.rs` | Cross-project references and external spec import |
| `github.rs`, `comment.rs` | GitHub metadata, drift issues, and PR summaries |
| `agents.rs`, `hooks.rs`, `mcp.rs` | Coding-agent skills, Git hooks, and JSON-RPC integration |

## Design principles

**Deterministic local core.** Spec checking, generation, scoring, dependency analysis, and lifecycle enforcement do not call a model or require an API key.

**Hybrid extraction.** Regex extraction is portable and remains the default. Tree-sitter AST extraction is available for supported languages when `parse_mode = "ast"` is configured. Per-language reference pages document the exact behavior and caveats.

**Fail-closed evidence.** Scope approval, verification, scoped review, and finalization are
digest-bound. Changes to scoped code, tests, configuration, file kind, executable mode, or
contract inputs invalidate stale evidence. Strict policy adds validators to the same evidence path.

**Git-native history.** Canonical specs, semantic deltas, requirements, decisions, and evidence remain reviewable as ordinary files. New changes archive on the same PR before GitHub merges the delivery.

**One engine for humans and agents.** Native skills present the deterministic CLI interview conversationally; they do not create a separate agent-only lifecycle.

## Validation pipeline

Ordinary `specsync check` performs structural validation; it does not audit active change workspaces or archives, even when SDD is enabled.

A successful check validates configured structure, exported API names, source mappings, dependency declarations, and supported schema rules. It does not prove that arbitrary natural-language requirements describe the implementation; reviewers and product tests establish those behaviors.

### Optional lifecycle validation

Use `change check` for scoped evidence and spec-to-code validation, and `change audit` for active-workspace and living-spec health. Lifecycle commands enforce applicable approval, semantic delta, task, evidence, and path-coverage policy. Product tests run separately in CI.

Approval digests bind recorded approval to content. The actor/reviewer label is not authenticated identity. Signed provenance and a required policy-verification check must be configured separately when identity or provenance enforcement is required; recording a signature or using soft mode alone is not that gate.

### 1. Structural contract

- Parse frontmatter and required fields
- Verify source files and dependency specs exist
- Require configured `##` sections
- Validate requirement and companion conventions

Draft specs may name planned files when the top-level `require_draft_files` setting is `false` (the default)
and skip required-section checks. Review specs may omit Public API. Other scaffold warnings
still become failures in strict mode.

### 2. API and schema surface

- Detect each source language
- Extract public symbols using its configured parser
- Compare symbols with backtick-quoted Public API entries
- Compare documented database tables and columns with migrations

For specs beyond draft/review, spec-only symbols are errors and code-only symbols are warnings
that become failures in strict mode. Draft and review specs skip API-symbol comparison.
Undocumented schema details also warn.

### Separate dependency graph check

`specsync deps --strict` maps source imports to owning specs and compares them with `depends_on`,
rejecting undeclared imports, missing modules, and cycles. Ordinary `check` validates declared
local dependency targets; it does not run this import-graph analysis.

### Coverage and separate quality scoring

`check --require-coverage <percent>` enforces file coverage. `specsync coverage` reports file
and LOC coverage. Run `specsync score` separately for quality scoring of frontmatter, sections,
API completeness, depth, and freshness; ordinary `check` does not run that scoring command.

## Adding a language

1. Add or update the extractor in `src/exports/`.
2. Register extensions, test exclusions, and parser support.
3. Add focused fixtures for visibility, comments, strings, re-exports, and malformed input.
4. Update the language lists, and the registry data in `site/src/data/languages.json` and `site/src/data/languages/` when the language has a profile there.
5. Run the full export verification suite and strict SpecSync check.

Extractors must fail safely on unreadable input and must not require a language compiler or server at runtime.

## Important dependencies

| Crate | Purpose |
|---|---|
| `clap` | CLI parsing |
| `serde`, `serde_json` | Configuration, policy, evidence, and JSON output |
| `regex` | Portable parsing and extraction |
| `tree-sitter-*` | Optional AST-backed language extraction |
| `walkdir` | Project discovery and coverage |
| `sha2` | Cache and lifecycle evidence digests |
| `fs2` | The exclusive lifecycle lock (`change.lock`) |
| `cap-std` | Confined reads and writes inside the project and SpecSync's own state folders |
| `notify` | Watch mode |
| `ureq` | Registry, import, and GitHub HTTP access—not AI inference |

See the [spec format](spec-format.md), [workflow](workflow.md), and [language reference](/spec-sync/languages/) for the user-facing contracts implemented by these layers.
