---
title: "Configuration"
section: "Reference"
order: 1
---

SpecSync 6.0 separates canonical validation settings from the verified SDD policy:

- `.specsync/config.toml` configures specs, source discovery, rules, maturity guards, and integrations.
- `.specsync/sdd.json` enables and protects the change lifecycle, meaningful paths, verification commands, and custom artifacts.

Neither file accepts provider credentials or model commands.

## Initialize

```bash
specsync init
```

New projects receive the current layout. Existing projects can migrate configuration with
`specsync migrate` and explicitly adopt the current verified lifecycle with
`specsync change adopt`. Adoption sets `enabled: true` on a policy written off and otherwise
preserves existing policy and lifecycle evidence byte-for-byte, records the pre-v2 cutoff, and
routes subsequent changes through the 6.0 single workflow. Existing
v1 changes must already be present at the trusted cutoff; adoption is atomic and fails without
changing the project when that compatibility condition is not met.

Configuration resolution is:

```text
.specsync/config.toml
.specsync/config.json      legacy fallback
.specsync.toml             legacy fallback
specsync.json              legacy fallback
defaults
```

## Canonical TOML

```toml
specs_dir = "specs"
source_dirs = ["src"]
schema_dir = "db/migrations"
schema_pattern = "CREATE (?:VIRTUAL )?TABLE(?:\\s+IF NOT EXISTS)?\\s+(\\w+)"
exclude_dirs = ["__tests__"]
exclude_patterns = ["**/__tests__/**", "**/*.test.ts"]
source_extensions = ["rs", "ts"]
include_extensionless = true
required_sections = ["Purpose", "Public API", "Invariants", "Behavioral Examples", "Error Cases", "Dependencies", "Change Log"]
export_level = "member"
parse_mode = "ast"
enforcement = "strict"
task_archive_days = 30

[rules]
max_changelog_entries = 20
require_behavioral_examples = true
min_invariants = 1
max_spec_size_kb = 50
require_depends_on = false

[github]
repo = "owner/repo"
drift_labels = ["spec-drift"]
verify_issues = true

[companions]
design = true
```

All keys use `snake_case`. `specsync migrate` preserves explicit empty arrays and refuses lossy conversion when legacy custom rules cannot be represented safely.

## Core options

| Option | Type | Default | Purpose |
|---|---|---|---|
| `specs_dir` | string | `"specs"` | Recursive canonical spec directory |
| `source_dirs` | string[] | auto-detected or `src` | Source directories and, from 6.1.1, exact Cargo target files used for coverage and generation |
| `schema_dir` | string | unset | SQL migration directory |
| `schema_pattern` | string | built-in CREATE TABLE pattern | Table-name capture regex |
| `required_sections` | string[] | seven contract sections | Required `##` headings |
| `exclude_dirs` | string[] | common test directories | Directory exclusions. In a Godot project, list `addons` to leave third-party GDScript out when Git tracks it. Untracked files that Git ignores are already left out of coverage, unless a spec names the file or `source_dirs` names the folder |
| `exclude_patterns` | string[] | common test globs | Additive source exclusions |
| `source_extensions` | string[] | all supported | Restrict source discovery |
| `include_extensionless` | boolean | `false` | Add files without a filename extension to source discovery |
| `require_draft_files` | boolean | `false` | Require files mapped by draft specs to exist. When `false`, a draft may name a planned source file that does not exist yet and gets a notice instead of an error |
| `export_level` | `member` or `type` | `member` | Public-symbol validation depth |
| `parse_mode` | `regex` or `ast` | `regex` | Extraction strategy where AST support exists |
| `enforcement` | `warn`, `enforce-new`, or `strict` | `strict` | Default failure policy. `strict` exits 1 on any validation error; `warn` reports and exits 0 |
| `task_archive_days` | integer | unset | Age threshold used by task archival |

An omitted or empty `source_extensions` list continues to select all supported language extensions. Set `include_extensionless = true` to additionally discover files such as `bin/tool`; it is additive whether `source_extensions` uses the defaults or an explicit list.

## Cargo target source selections (6.1.1)

A declared Cargo library or binary beside the project manifest is an exact file
selection. For example, `[lib] path = "lib.rs"` can make `specsync init` write:

```toml
source_dirs = ["lib.rs", "src"]
```

`lib.rs` selects only that validated target; it does not recursively scan the
project root, build output or unrelated scripts. An explicitly selected directory
such as `.` still keeps its stated scope. The target file remains owned by its
Cargo package or declared binary. Literal workspace members whose manifests are
resolved keep whole-member scan boundaries, including when the root package or
another member declares a target inside one of them. Cargo workspace glob members
such as `members = ["crates/*"]` are not expanded for manifest-based target
ownership; that is a separate existing limitation.

Exact-file `source_dirs` entries require a **6.1.1 or newer reader**. Released
6.1.0 skips these file entries, so a downgrade can silently leave the target out of
coverage and generation. If another source directory remains, 6.1.0 can still
report 100% coverage of the reduced file set, even with `--require-coverage 100`.
Check `specsync --version` and use 6.1.1 or later; the coverage percentage alone
does not prove the reader understands these entries. There is no silent
backward-compatibility guarantee.

## Validation rules

The `[rules]` table controls spec-quality constraints:

| Key | Purpose |
|---|---|
| `max_changelog_entries` | Warn when a Change Log needs compaction |
| `require_behavioral_examples` | Require a populated Behavioral Examples section |
| `min_invariants` | Set the minimum invariant count |
| `max_spec_size_kb` | Warn on oversized specs |
| `require_depends_on` | Require explicit dependencies |

`require_draft_files` is a top-level setting (see Core options), not a `[rules]` key: placed
under `[rules]` it is ignored with an "unknown rule" warning. Missing source files remain errors
for non-draft specs. Drafts skip required-section and
API-symbol validation; review specs skip API-symbol validation and may omit Public API.
Other scaffold warnings can still fail `check --strict`.

## Maturity lifecycle guards

Module maturity (`draft`, `review`, `active`, `stable`, `deprecated`, `archived`) is separate from the SDD delivery lifecycle. Configure allowed states, age guidance, and transition guards in TOML:

```toml
[lifecycle]
track_history = true
allowed_statuses = ["draft", "review", "active", "stable", "deprecated", "archived"]

[lifecycle.max_age]
draft = 30
review = 14

[lifecycle.guards."review->active"]
min_score = 80
require_sections = ["Behavioral Examples", "Error Cases"]
no_stale = true
stale_threshold = 5
message = "Resolve drift before activation"
```

Use `specsync lifecycle`, `specsync stale`, and `specsync score` to inspect these policies. They do not replace the verified SDD states described below.

## Verified SDD policy

`.specsync/sdd.json` is versioned independently so upgrading cannot silently introduce new CI gates:

```json
{
  "version": 2,
  "enabled": true,
  "require_change_for_meaningful_files": true,
  "meaningful_paths": ["src/", "tests/", "site/", ".github/", "Cargo.toml"],
  "ignored_paths": [".specsync/", "specs/"],
  "verification_commands": ["fledge run test"],
  "custom_artifacts": {},
  "principles_file": null
}
```

`verification_commands` is retained on the policy file for adopters who still list them, but `change check` does not execute the list. Spec↔code sync is the verifier; CI owns the project's tests. Text `change check` (including `--commit`) and `change audit` print one stderr note counting the configured commands they did not run, across `verification_commands`, `component_verification_commands`, and `strict_verification_commands`. Their successful JSON output carries the same commands, deduplicated in that policy order, as top-level `configured_commands_not_run`; the list is `[]` when none is configured. The note never changes the verdict or runs a command. Empty those lists to stop the note. Committed policy/configuration files remain meaningful even if a broad ignored path would otherwise cover them.

`custom_artifacts` maps an artifact name to a project-owned Markdown template. `principles_file` names a standing principles file. When a change opens, SpecSync shows that file beside the lessons already written for the modules the change touches. A draft is asked which of those lessons or principles constrain it, and "none" is a complete answer. `specsync rules` names the file. When that file is not on disk, the command says it is missing. A `.specsync/sdd.json` that cannot be parsed is an error, not "no principles file". SpecSync does not copy lessons into it. A lesson becomes a standing rule only when a person writes it there.

### Keeping another tool's records out of verification

Another tool may keep its records beside your project, in a directory of its own, and write them between `change check` and `change review`. Chough writes `.chough/`, for example. Any file there makes the recorded verification stale, because the verification digest covers every project file. `ignored_paths` does not help, because it only decides coverage. Neither do `config.toml` `exclude_dirs` and `exclude_patterns`, which only decide spec scanning.

`verification_ignored_paths` names such directories. It is empty by default:

```json
{
  "verification_ignored_paths": [".chough/"]
}
```

What it does: files under a listed directory, tracked or untracked, do not change the verification project-input digest. Writing, editing, deleting or committing them does not stale verification. From SpecSync 6.5.0, a commit after `change review` that touches only listed directories does not stale the review either; before 6.5.0 any such commit did.

What still stales the review: a commit after `change review` that touches any other project file. The change's own lifecycle records are the exception.

What it does not do:

- It does not change coverage. That is `ignored_paths`.
- It does not change spec scanning. That is `config.toml` `exclude_dirs` and `exclude_patterns`.
- It does not change what `change check --commit` stages.

The rules. An entry that breaks one is refused with a message naming the entry and the rule:

- Each entry is a directory prefix ending in `/`, relative to the project root like every other path in `sdd.json`. Globs and pattern characters (`*`, `?`, `[`, `]`, `{`, `}`, `!`), `..`, `.` or empty components, backslashes, control characters and absolute paths are refused. So is an entry that is, or lies under, a symlink on disk. An entry that does not exist yet is allowed.
- At most 8 entries, each at most 128 bytes, with no duplicates and no entry inside another.
- No overlap, ignoring ASCII case, with `.specsync/`, the specs tree, a `source_dirs` entry, the `config.toml` `schema_dir`, any `meaningful_paths` scope, a file listed in any spec's `files:`, a path-form `depends_on` entry or a file named in a spec's `Consumed By` table, an SDD policy file, the `principles_file` or a `custom_artifacts` template. `change check` reads all of these, so a hidden edit to any of them could change its verdict. Listing a directory in `ignored_paths` does not change this: `tests/fixtures/` and `.github/workflows/` stay refused under the default policy. A path below a `source_dirs` entry is not source when one of its components below that entry is exactly a `config.toml` `exclude_dirs` name, because the source walk never enters it. So with code at the root (`source_dirs = ["."]`) and `exclude_dirs = [".chough"]`, the entries `.chough/sessions/`, `.chough/archive/` and `.chough/bugs/` are accepted. The excluded name must match the spelling on disk, even on a case-insensitive filesystem (`.Chough/sessions/` stays refused when the exclusion is `.chough`). An excluded name at or above a `source_dirs` root excludes nothing below it (`source_dirs = [".chough/tools"]` keeps `.chough/tools/cache/` refused). Every other rule above still applies to such an entry, and `exclude_patterns` does not count. A project whose `meaningful_paths` is `.` cannot use the list.
- No overlap with a change's declared `--path`. That change is refused at `change new`, `change answer <id> affected_paths`, `change approve`, `change check`, `change review` and `change finalize`.

The limit: SpecSync cannot tell whether your tests or CI read files under these directories. If they do, editing those files leaves verification current without your tests running again. Only list directories your build and tests never read. While the list is non-empty, `change status` and `change check` print it under `Verification ignores:` with this note, and `change status --json` reports it as `summary.verification_ignored_paths`.

Where an invalid entry shows up: `change new`, `answer`, `approve`, `check`, `review`, `finalize`, `ship` and `audit` refuse it as an invalid SDD policy, `change status` names it as the next action, and `change ship-status` lists it as a blocker. `specsync check` does not read the list.

Editing the list is an edit to `.specsync/sdd.json`. It needs a covering change when your policy requires one, and it stales existing verification.

Compatibility: SpecSync versions before 6.1.2 ignore the key and treat evidence recorded with it as stale. Raise the SpecSync version your CI pins before adding an entry.

## Custom modules

Override automatic source ownership when a module spans unusual paths:

```toml
[modules."auth"]
files = ["src/auth/service.ts", "src/auth/middleware.ts"]
depends_on = ["database"]
owns = ["tests/auth", "Package.swift"]

[modules."api"]
files = ["src/routes/"]
depends_on = ["auth", "database"]
```

`owns` gives a module paths beyond its spec's `files:` for the change lifecycle — a file, or a directory that owns everything beneath it. An acceptance manifest signs an owned path under the module instead of the reserved `@exact:test` / `@exact:delivery` owners, so a later change can `change supersede` it under that module even when the change that first signed it is archived. Owned paths are not source mappings: `check` demands no spec coverage for them, and nothing under `.specsync/` can be owned.

## GitHub integration

```toml
[github]
repo = "CorvidLabs/spec-sync"
drift_labels = ["spec-drift", "needs-update"]
verify_issues = true
```

The repository is auto-detected from Git when `repo` is omitted.

## Agent-native enrichment

`specsync generate` is deterministic and local. Use `specsync agents install` or `specsync mcp` to let an existing coding agent enrich artifacts under that agent's own credentials and permissions. Legacy AI configuration keys are ignored with migration guidance; their values are never printed or executed.

See [AI and coding agents](integrations/ai-agents.md) and the [workflow guide](workflow.md) for the surrounding lifecycle.
