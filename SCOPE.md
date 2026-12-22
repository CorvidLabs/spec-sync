# SpecSync Scope

This document summarizes the shipped product boundary and what remains explicitly deferred.

## In Scope (Shipped)

### Core Validation
- Bidirectional spec-to-code validation (check, coverage, score)
- Export extraction for 34 language families, from TypeScript and Rust to GDScript (the full list is in the [README](README.md#supported-languages))
- Required section enforcement, frontmatter validation
- Quality scoring with letter grades and improvement suggestions
- `--strict` and `--require-coverage` for CI gating

### Deterministic, Agent-Native Generation
- `specsync generate` creates deterministic local spec scaffolds
- `specsync agents install` integrates Claude Code, Cursor, Codex, and Gemini
- `specsync mcp` exposes deterministic validation and generation tools
- SpecSync stores no inference credentials and never sends source to a model or executes an AI command

### Cross-Project References
- `depends_on: ["owner/repo@module"]` syntax in spec frontmatter
- `specsync resolve` — local dependency resolution with existence checks
- `specsync resolve --remote` — opt-in remote registry fetching via GitHub
- `.specsync/registry.toml` — declares available specs per repo
- `specsync init-registry` — auto-generates registry from existing specs
- Cross-project refs are **metadata only** in `specsync check` (no CI cost)

### Companion Files
- `requirements.md` — product requirements, user stories, acceptance criteria (authored by Product/Design)
- `tasks.md` — checkbox-driven work tracking, multi-role sign-offs (Product, QA, Design, Dev)
- `context.md` — agent briefing with key decisions, files to read, status
- `testing.md` — test strategy and requirement-to-test evidence
- Auto-generated alongside every new spec via `generate` and `add-spec`

### CLI
- `check` — validate specs (default command)
- `coverage` — file and LOC coverage report
- `generate` — deterministically scaffold specs
- `score` — quality scoring
- `resolve` — dependency resolution (local + optional remote)
- `deps` — dependency graph check, with `--mermaid` and `--dot` output
- `add-spec` — scaffold a single new spec with companions
- `init` — create `.specsync/` (`config.toml`, the version stamp, `sdd.json` with the change workflow off); `registry.toml` comes from `init-registry`
- `init-registry` — create registry file
- `change` — opt-in verified change lifecycle (`change adopt` turns it on; `check` never inspects it)
- `watch` — continuous validation on file changes
- `mcp` — MCP server mode for AI agent integration
- `doctor` — list problems in the change records, with fixes
- `history` — print a module's Change Log with its history fragments
- The full list is in the [CLI reference](site/src/content/docs/cli.md)
- All commands support `--json` output

### VS Code Extension
- Real-time spec validation with inline diagnostics (errors + warnings)
- CodeLens quality scores on spec files
- Coverage and scoring webview reports with VS Code theme integration
- Five commands: Validate Specs, Show Coverage, Score Spec Quality, Generate Missing Specs, Initialize Config
- Persistent status bar with pass/fail/error state indicators
- Debounced validate-on-save (500ms)
- Configurable binary path, validate-on-save toggle, inline score toggle
- Installed from a VSIX built in this repository; it is not on the VS Code Marketplace

### Configuration
- `.specsync/config.toml` (TOML); legacy `specsync.json` / `.specsync.toml` are still read as a fallback

### Platforms
- Linux and macOS binaries (x86_64 and aarch64). The Linux glibc binaries start on glibc 2.35 or newer (Ubuntu 22.04, Debian 12 and newer); a static musl binary per architecture starts on any Linux below that (#882). No Windows binary is built or published as of 6.0

## Out of Scope (Deferred / Not Planned)

### Dependency Graph Viewer
SpecSync does not draw graphs itself. `specsync deps --mermaid` and `--dot` print the graph for
another tool to render.

### Automatic Cross-Repo CI Validation
Every repo checking every other repo's references in CI is explicitly **not** in scope.
Cross-project refs are declarative metadata. `--remote` is opt-in and meant for
manual or periodic checks, not default CI runs.

### Registry Federation / Discovery
No central registry service. Each repo hosts its own `.specsync/registry.toml`.
Discovery is manual (you know which repos you depend on).

### Spec Diffing / Migration
No automatic spec migration between versions. Specs are human-authored documents.

### Lock Files / Version Pinning
No lock file for cross-project dependencies. Refs point to HEAD.
Pinning to specific versions is not planned.

## Design Principles

1. **Zero CI cost by default** — `specsync check` never hits the network
2. **Opt-in complexity** — remote resolution and external integrations are explicit
3. **Language-agnostic** — works with any codebase that has source files
4. **Human-first, AI-friendly** — specs are readable markdown, parseable by agents
5. **Minimal config** — works out of the box with sensible defaults
