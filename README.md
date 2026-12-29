<div align="center">

# SpecSync

[![GitHub Marketplace](https://img.shields.io/badge/Marketplace-SpecSync-blue?logo=github)](https://github.com/marketplace/actions/spec-sync)
[![spec coverage](https://img.shields.io/endpoint?url=https://corvidlabs.github.io/spec-sync/badges/coverage.json)](https://corvidlabs.github.io/spec-sync/)
[![CI](https://github.com/CorvidLabs/spec-sync/actions/workflows/ci.yml/badge.svg)](https://github.com/CorvidLabs/spec-sync/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/specsync.svg)](https://crates.io/crates/specsync)
[![Downloads](https://img.shields.io/crates/d/specsync.svg)](https://crates.io/crates/specsync)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**Turn requirements into module contracts that fail CI when code drifts—without losing the decisions and evidence around the fix.**

Rust · single binary · 35 language families · no SpecSync API key required

[Install](#install) · [Quick start](#quick-start) · [Verified change workflow](#verified-change-workflow) · [Live documentation](https://corvidlabs.xyz/spec-sync/docs/) · [Examples](#executable-examples) · [Comparisons](#how-it-compares)

</div>

---

## Install

The GitHub **6.6.0** release is the published binary, and crates.io serves 6.6.0.
The Action examples below pin `@v6.6.0` and `version: '6.6.0'`, and the main wrapper
defaults to published 6.6.0. The Homebrew formula serves 6.6.0 too. See [the 6.6.0 release handoff](docs/releases/6.6.0.md).
Confirm what you received with `specsync --version`, and pin all lifecycle writers and CI to
the same 6.x version.

### Cargo

```bash
cargo install specsync
```

### Homebrew

```bash
brew install CorvidLabs/tap/spec-sync
```

### GitHub Action

```yaml
- uses: CorvidLabs/spec-sync@v6.6.0
  with:
    version: '6.6.0'
    strict: 'true'
    require-coverage: '100'
```

Use the explicit `@v6.6.0` Action and binary pins shown above for release gates.
`@v6.0.0` still defaults the download to `6.0.0-rc.14`, so pass `version: '6.0.0'` only
when using that older tag. This main wrapper's omitted-input default is published
`6.6.0`, following supported-platform asset and Action checks. The immutable
`@v6.6.0` tag still embeds default `6.4.2`: explicitly pass `version: '6.6.0'` with
that tag for its new binary. Floating `@v6` advances to this wrapper commit only after
its actual consumer checks pass; the immutable `@v6.6.0` ref is never moved here.

Minimal immutable configuration:

```yaml
- uses: CorvidLabs/spec-sync@v6.6.0
  with:
    version: '6.6.0'
```

### Pre-built binaries

Download Linux or macOS binaries from [GitHub Releases](https://github.com/CorvidLabs/spec-sync/releases).

| Linux download | Starts on |
|---|---|
| `specsync-linux-x86_64`, `specsync-linux-aarch64` | glibc 2.35 or newer: Ubuntu 22.04, Debian 12 and newer |
| `specsync-linux-x86_64-musl`, `specsync-linux-aarch64-musl` | Any Linux of that architecture, including Alpine (static). Use these below the glibc floor |

On a system older than the floor, a glibc download stops before it prints anything, with
`version 'GLIBC_2.xx' not found`. Take the musl download for your architecture instead. Every
release runs each Linux download on Ubuntu 22.04 and Debian 12, and the musl ones also on
Debian 11 and Alpine, before publishing it.

Releases up to and including 6.2.0 predate this floor
([#882](https://github.com/CorvidLabs/spec-sync/issues/882)): their glibc downloads need glibc
2.39, and they have no ARM64 musl download. On those versions use `specsync-linux-x86_64-musl`,
or build from source with `cargo install specsync --locked`.

SpecSync is built and qualified for macOS and Linux. No Windows binary is published, and CI
does not build or test Windows (#735). On Windows, run SpecSync in **WSL 2**, or build it from
source with `cargo install specsync --locked`.

## A contract change in 60 seconds

Start with product intent in `specs/auth/requirements.md`:

```markdown
### REQ-auth-004
The system SHALL let a signed-in user revoke every active session.
```

Refine it into the durable module contract in `specs/auth/auth.spec.md`:

```markdown
| Name | Kind | Description |
|---|---|---|
| `revoke_all_sessions` | function | Revokes every session owned by the current user. |
```

Now a developer adds a second public export without updating the contract:

```rust
pub fn revoke_all_sessions(user_id: UserId) -> Result<usize, SessionError> { /* ... */ }
pub fn revoke_session(session_id: SessionId) -> Result<(), SessionError> { /* new */ }
```

The same check runs locally and in CI:

```console
$ specsync check --strict
specs/auth/auth.spec.md
  ✓ Frontmatter valid
  ✓ All source files exist
  ✓ All required sections present
  ⚠ 1/2 exports documented
  ⚠ Undocumented export 'revoke_session' from src/auth.rs
  ✓ All dependency specs exist

1 specs checked: 1 passed, 2 warning(s), 0 failed
File coverage: 1/1 (100%)
LOC coverage:  2/2 (100%)

--strict mode: 2 warning(s) treated as errors
```

The fix preserves more than a generated document:

```text
requirements.md  why the behavior exists and how success is judged
auth.spec.md      the module/API contract checked against code
context.md        decisions, constraints, and files the next agent needs
testing.md        requirement-to-test evidence
<change-id>/      approved deltas, verification, and the delivery audit trail
```

Add the missing contract row—or make the export private—then rerun the check. CI turns green while the requirement, context, evidence, and exact contract change remain reviewable in Git.

[Read the adversarial proof](site/src/content/docs/comparisons/adversarial-proof.md)

## What SpecSync catches

SpecSync validates Markdown module specs (`*.spec.md`) against source code in both directions.

| Drift | Result |
|---|---|
| Code exports something absent from its spec | Warning; fails in strict mode |
| A spec documents an export missing from code | Error |
| A referenced source file was deleted | Error |
| A required spec section is missing | Error |
| A declared dependency does not exist | Error |
| A source import is undeclared | Strict dependency error |
| A documented database table or column is missing | Error |
| A schema column is undocumented or has a type mismatch | Warning |

Validation follows spec status: draft and review specs skip export comparison. A draft may
map a not-yet-created file as a planned source notice unless `require_draft_files = true`.
Active specs still fail on missing mapped files; strict mode still rejects scaffold warnings.

It also provides a verified spec-driven development lifecycle, coverage gates, quality scoring, dependency analysis, cross-project references, Git hooks, editor integration, and agent-native workflows.

SpecSync's core is deterministic and local. It does not require a hosted SpecSync service, Corvid AI account, provider key, or embedded model. Claude, Cursor, Codex, Gemini, and other coding agents use the same CLI and lifecycle through their own permissions.

A successful structural check does not prove arbitrary natural-language behavior or execute product tests. Reviewers and product tests establish those behaviors; keep those checks in CI.

## Verified change workflow

SpecSync 6.0 keeps one change package and one user-facing path from scope to merge:

```bash
specsync change new "Add passkeys" --spec auth --path src/auth.rs --json
specsync change answer add-passkeys acceptance_criteria \
  "A registered passkey authenticates the user" --json
# answer the remaining interview questions and complete the selected artifacts/deltas
specsync change approve add-passkeys --actor "Ada"

# implement the approved contract and run product tests
specsync change check add-passkeys --commit
# run the local verify lane; CI does not test a tip whose change is still open
# after the human implementation review of the package, diff, delta and evidence:
specsync change review add-passkeys --reviewer "Ada"
specsync change finalize add-passkeys
# no commit between review and finalize; finalize commits the archive move
# then push the archive commit, wait for CI on that tip, and merge
```

The hosted Archive gate refuses while any change is open, so the closeout is archive-first:
finish it locally before you wait on CI. A push before the review only shows the work early:
expect the Archive gate red and do not wait on it.

The scope approval binds the content it approved, not the identity of whoever approved it. The
reviewer may be that same person. Actor/reviewer labels, relayed decisions and stored provider
declarations are claims, not authenticated identity; configure hosted checks and signed provenance
policy separately when authentication is required. An agent that records a decision a person made
elsewhere adds `--words "<their exact words>" --where "<where and when>" --recorded-by "<agent>"`
to `change approve` or `change review`, and `change status` shows it as a relayed claim. Such a
change is recorded at workflow version 3, so SpecSync 6.2.0 and older refuse it instead of dropping
the relay: once a repository records one relayed decision, every machine that runs change commands
there needs SpecSync 6.3.0 or later, while check-only uses (the Action and Trust pinned at 6.2.0)
keep working. Relays on legacy workflow-v1 (portable 5.0.1) changes are not gated, and approve and
review say so.
`change check` materializes approved deltas and records scoped structural verification; it does
not execute project tests. `finalize` archives the package on the same PR. Merge only after
all active changes on the PR are archived. Use `change status` for eligible recovery, including
workflow-v2 `reopen` when accepted or archived evidence becomes stale.

[Read the workflow guide](site/src/content/docs/workflow.md) or run the [complete lifecycle example](examples/sdd-lifecycle/).

## Quick start

```bash
# Initialize configuration with the change workflow off
specsync init

# Write a source file first so the scaffold can bind it
mkdir -p src
cat > src/auth.ts <<'EOF'
export function login(): boolean {
  return true;
}
EOF

# Scaffold a module contract and companion files
specsync add-spec auth

# Validate. A fresh scaffold still has stub sections, so this is a warning
# pass — fill Purpose, Invariants, examples, and errors before `--strict`.
specsync check

# Measure coverage and spec quality
specsync coverage
specsync score --all

# Install native coding-agent workflows and Git hooks
specsync agents install
specsync hooks install
```

For an existing 4.x project, use the guided migration and adoption flow described in the [configuration](site/src/content/docs/configuration.md) and [workflow](site/src/content/docs/workflow.md) guides.

## Specs and companion files

Each module keeps one executable contract and focused context beside it:

```text
specs/auth/
├── auth.spec.md      validated module contract
├── requirements.md  stable requirements and acceptance criteria
├── tasks.md         active work, roadmap, and test debt
├── context.md       architectural decisions and current state
└── testing.md       automated, manual, and edge-case evidence
```

| Artifact | Durable responsibility |
|---|---|
| `*.spec.md` | Source files, public API, invariants, behavior, errors, dependencies, and a frozen Change Log |
| `history/<change-id>.md` | One fragment per change `change check` records; `specsync history <module>` prints the whole log |
| `requirements.md` | Stable `REQ-*` identities, normative SHALL statements, and acceptance criteria |
| `tasks.md` | Work still to do; requirements are not checkboxes |
| `context.md` | Decisions, constraints, key files, and handoff state |
| `<module>.3md` (optional) | First plane is context; later planes are lessons. When it parses, it replaces `context.md` as the lesson source |
| `testing.md` | Requirement traceability, automated coverage, manual QA, and adversarial cases |
| `.specsync/changes/<change-id>/` | Proposed deltas, approvals, verification, and closing evidence |

[Read the complete spec format](site/src/content/docs/spec-format.md), [companion-file reference](site/src/content/docs/companion-files.md), and [workflow conventions](site/src/content/docs/workflow.md).

## Architecture

One local binary does the work. Editors, the GitHub Action, MCP clients and agent skills all run
the same CLI. `check` is the drift check. `change` is the opt-in lifecycle that leaves its
evidence in Git.

```mermaid
flowchart LR
    users([Developers, coding agents,<br/>VS Code, MCP clients, CI]) --> cli[[specsync]]
    cli --> check[check<br/>spec vs code drift]
    cli --> change[change<br/>new, approve, check,<br/>review, finalize]
    check --> repo[(specs/ + source)]
    change -->|scoped sync| check
    change --> evidence[(.specsync/changes/<br/>then archive/)]
```

The [high-level design](docs/HLD.md) covers the components, the change state machine, sequence
diagrams for the key commands, the evidence files and digests, and CI, Trust and release.

## Documentation

| Start here | Reference and integration |
|---|---|
| [Why SpecSync?](site/src/content/docs/why-specsync.md) | [CLI reference](site/src/content/docs/cli.md) |
| [Quick start](site/src/content/docs/quickstart.md) | [Configuration](site/src/content/docs/configuration.md) |
| [Workflow guide](site/src/content/docs/workflow.md) | [Spec format](site/src/content/docs/spec-format.md) |
| [Semantic deltas](site/src/content/docs/deltas.md) | [Language registry](site/src/data/languages.json) |
| [Companion files](site/src/content/docs/companion-files.md) | [Adopting SpecSync in a repository](docs/ADOPTING.md) |
| [Architecture](site/src/content/docs/architecture.md) | [Cross-project references](site/src/content/docs/cross-project-refs.md) |
| [AI and coding agents](site/src/content/docs/integrations/ai-agents.md) | [GitHub Action](site/src/content/docs/integrations/github-action.md) |
| [Live docs hub](https://corvidlabs.xyz/spec-sync/docs/) | [VS Code extension](site/src/content/docs/integrations/vscode-extension.md) |

## Executable examples

The examples create disposable projects and run the real CLI:

- [Complete SDD lifecycle](examples/sdd-lifecycle/)
- [Five evolving product epics](examples/sdd-five-epics/)
- [Ordered concurrent changes](examples/sdd-concurrent-changes/)
- [CI gate](site/src/content/examples/ci-gate.mdx)
- [Polyglot project](site/src/content/examples/polyglot.mdx)
- [Rust workspace](site/src/content/examples/rust-workspace.mdx)

## How it compares

SpecSync can stand alone or enforce the implementation layer beneath planning-oriented tools:

- [SpecSync vs. Spec Kit](site/src/content/docs/comparisons/spec-kit.md)
- [SpecSync vs. OpenSpec](site/src/content/docs/comparisons/openspec.md)
- [Use SpecSync, Spec Kit, and OpenSpec together](site/src/content/docs/comparisons/using-together.md)
- [Adversarial detection and knowledge-preservation proof](site/src/content/docs/comparisons/adversarial-proof.md)

## Supported languages

SpecSync auto-detects source files and public exports across 35 language families (Lisp covers
Common Lisp, Scheme and Emacs Lisp; TypeScript covers JavaScript):

TypeScript/JavaScript, Rust, Go, Python, Swift, Kotlin, Java, C#, Dart, PHP, Ruby, YAML, C, C++, Scala, Crystal, Nim, Erlang, Elixir, Perl, Common Lisp, Scheme, Emacs Lisp, Haskell, Lua, R, OCaml, Groovy, F#, Clojure, D, Objective-C, Bash, PowerShell, Vala, GDScript, and Corvid.

See the [detailed language profiles](site/src/data/languages.json) for 12 representative stacks and the
[extractor source](src/exports/) for exact support, export detection, and test exclusions across all 35 families.
GDScript, new in 6.6.0, is described in the [spec format guide](site/src/content/docs/spec-format.md#gdscript).

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md), run the relevant tests, and keep specs synchronized with public behavior.

Security issues should follow [SECURITY.md](SECURITY.md), not a public issue.

## License

MIT — see [LICENSE](LICENSE).
