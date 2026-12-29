---
title: "SpecSync"
section: "Getting started"
order: 0
---

Verified spec-driven development and bidirectional spec-to-code validation. Written in Rust. Single binary. 35 languages.

[Get Started](quickstart.md)
[Why SpecSync?](why-specsync.md)
[View on GitHub](https://github.com/CorvidLabs/spec-sync)

---

## The Problem

Specs reference functions that were renamed. Code exports things the spec doesn't mention. Nobody notices until someone reads the docs and gets confused. SpecSync catches this automatically by validating `*.spec.md` files against actual source code — in both directions.

| Direction | Severity |
|:----------|:---------|
| Code exports something not in the spec | Warning |
| Spec documents something missing from code | **Error** |
| Source file in spec was deleted | **Error** |
| DB table in spec missing from schema | **Error** |
| Column in spec missing from migrations | **Error** |
| Column in schema not documented in spec | Warning |
| Column type mismatch between spec and schema | Warning |
| Required section missing | **Error** |

---

## Quick Start

```bash
cargo install specsync          # crates.io serves 6.6.0
specsync --version              # specsync 6.6.0
specsync init                   # .specsync/config.toml; change workflow off
specsync add-spec auth          # scaffold a spec after you write a source file
# fill in specs/auth/ (the spec and its companions; Spec Format guide)
specsync check                  # the product: validate specs against code
specsync check --strict         # warnings become errors
specsync coverage               # see what's covered
specsync generate               # scaffold specs for unspecced modules
specsync score                  # quality-score your specs (0–100)
specsync agents install         # native coding-agent workflows
specsync hooks install          # agent instructions + git hooks
specsync mcp                    # MCP server for AI agents

# Optional: verified change workflow (SDD). Off until:
specsync change adopt
git add -A && git commit -m "Add SpecSync and adopt the change workflow"
specsync change new "Add auth" --spec auth --path src/auth.ts --json
# answer each question it returns, for example:
specsync change answer add-auth acceptance_criteria "login() returns true" --json
# then complete the selected artifacts and the auth delta (Workflow Guide)
specsync change approve add-auth --actor "Ada"
specsync change check add-auth --commit
# run your local verify lane; CI does not test a tip whose change is still open
# after the human implementation review:
specsync change review add-auth --reviewer "Ada"
specsync change finalize add-auth
# then push the archive commit, wait for CI, and merge
```

Approval refuses a definition that is still missing an answer or an artifact, and names the next
`specsync change answer` command or the unfinished file. The [Workflow Guide](workflow.md) walks
through each step.

---

## Supported Languages

All 35 extractors are auto-detected from file extensions with no per-language configuration:

TypeScript/JavaScript, Rust, Go, Python, Swift, Kotlin, Java, C#, Dart, PHP, Ruby, YAML, C, C++, Scala, Crystal, Nim, Erlang, Elixir, Perl, Lisp, Haskell, Lua, R, OCaml, Groovy, F#, Clojure, D, Objective-C, Bash, PowerShell, Vala, GDScript, and Corvid.

## Learn More

| New to SpecSync? | Already using it? |
|:-----------------|:-----------------|
| [Quick Start Guide](quickstart.md) — up and running in 5 min | [CLI Reference](cli.md) — commands, flags, and output formats |
| [Why SpecSync?](why-specsync.md) — comparison with alternatives | [Configuration](configuration.md) — `.specsync/config.toml` options |
| [Spec Kit comparison](comparisons/spec-kit/) — lifecycle and artifact differences | [OpenSpec comparison](comparisons/openspec/) — deltas, archives, and enforcement |
| [Use them together](comparisons/using-together/) — artifact equivalence and integration | [Adversarial proof](comparisons/adversarial-proof/) — what each core actually detects |
| [Spec Format](spec-format.md) — how to write specs | [Cross-Project Refs](cross-project-refs.md) — multi-repo validation |
| [Companion Files](companion-files.md) — requirements, tasks, context, and evidence | [Language Reference](/spec-sync/languages/) — extraction rules and caveats |
| [Workflow Guide](workflow.md) — full lifecycle | [AI Agents](integrations/ai-agents.md) — native skills + MCP |
| [Semantic Deltas](deltas.md) — how a change edits a spec | [GitHub Action](integrations/github-action.md) — CI setup |
| [Architecture](architecture.md) — how it works | [VS Code Extension](integrations/vscode-extension.md) — editor integration |
