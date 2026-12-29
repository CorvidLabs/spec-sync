---
spec: exports.spec.md
---

## User Stories

- As a developer, I want spec-sync to extract public exports from my source files automatically so that I can validate my specs against actual code
- As a TypeScript developer, I want all export forms recognized (named, default, re-exports, wildcard) so that nothing is missed
- As a Rust developer, I want plain `pub` and crate-visible `pub(crate)` items extracted from every listed file so a module spec captures both external API and crate collaboration contracts
- As a Python developer, I want `__all__` respected when present, with fallback to top-level definitions, so that my intended public API is what gets checked
- As a Go developer, I want uppercase identifiers recognized as exports so that Go's visibility convention is supported
- As a polyglot team, I want export extraction for all 35 supported languages so that spec-sync works across our entire codebase
- As a developer, I want test files automatically excluded from export extraction so that test helpers don't pollute the public API
- As a power user, I want an opt-in AST parse mode (`ParseMode::Ast`) for TypeScript, Python, Rust, C, C++, Scala, Erlang, Elixir, Perl, and Lisp/Scheme/Emacs Lisp so that I get higher-fidelity extraction with regex fallback when AST parsing fails
- As a capability-confined validator, I want export extraction from retained source text without
  ambient path resolution so that path replacement or wildcard imports cannot redirect validation

## Acceptance Criteria

- Supports 35 languages: TypeScript/JS, Python, Rust, Go, Java, Kotlin, Swift, Dart, C#, PHP, Ruby, YAML, C, C++, Scala, Crystal, Nim, Erlang, Elixir, Perl, Lisp (Common Lisp/Scheme/Emacs Lisp), Haskell, Lua, R, OCaml, Groovy, F#, Clojure, D, Objective-C, Bash, PowerShell, Vala, GDScript, Corvid
- Language detection is purely extension-based via `Language::from_extension` (no content sniffing)
- Symbols are deduplicated while preserving declaration order
- Unreadable files or unknown extensions return empty vector (no errors)
- TypeScript wildcard re-exports (`export * from`) are followed one level deep via `resolve_ts_import` file resolver
- Ruby visibility tracking correctly handles public/private/protected toggles
- PHP skips magic methods (`__construct`, `__toString`, etc.) and private members
- `ExportLevel::Type` filters (via `filter_type_level_exports`) to only class/struct/enum declarations; `Member` includes all public symbols
- `ParseMode::Ast` uses tree-sitter for TypeScript, Python, Rust, C, C++, Scala, Erlang, Elixir, Perl, and Lisp/Scheme/Emacs Lisp; falls back to regex for other languages (Nim, Crystal have no published tree-sitter grammar) or on empty/failed AST results
- Test file detection uses language-specific patterns (`.test.ts`, `_test.go`, `test_*.py`, etc.) plus well-known test directory names (`tests`, `__tests__`, `fixtures`, `mocks`, ...)
- All regex patterns are compiled once via `LazyLock` for performance
- Rust regex and AST modes include `pub` and `pub(crate)` declarations and re-exports across all listed files while excluding `pub(super)`, `pub(self)`, and `pub(in ...)`
- `get_exported_symbols_from_content` parses caller-supplied source text without reopening its
  logical path and does not resolve TypeScript wildcard imports through ambient filesystem paths

## Constraints

- Regex-based parsing is the default; AST parsing (tree-sitter) is opt-in via `ParseMode::Ast` and limited to TS/Python/Rust/C/C++/Scala/Erlang/Elixir/Perl/Lisp
- Must handle malformed or partial source files gracefully (best-effort extraction; never panic)
- Each language backend lives in its own file under `src/exports/` for maintainability
- Must strip comments before extracting exports to avoid false positives
- AST results that come back empty fall back to the regex backend automatically
- Supplied-content extraction must not derive additional filesystem authority from `file_path`

## Out of Scope

- AST/semantic analysis for languages other than TypeScript, Python, Rust, C, C++, Scala, Erlang, Elixir, Perl, and Lisp/Scheme/Emacs Lisp (notably Nim and Crystal, which have no published tree-sitter grammar crate)
- Extracting function signatures, parameter types, or return types
- Cross-file dependency resolution (except TypeScript wildcard re-exports, one level deep)
- Extracting private/internal symbols for any purpose

### REQ-exports-001

The `exports` module SHALL preserve truthful user-visible behavior for the pre-6.0 product fixes landed in this change, including error reporting and coverage/enforcement edges that those fixes address.

Acceptance Criteria
- Related `cargo test` coverage for `exports` remains green.
- No intentional regression of SpecSync 6.0 lifecycle verbs.

### REQ-exports-002

The TypeScript/JavaScript export scanner SHALL report statically named CommonJS exports in both regex and AST modes without changing existing ESM results.

Acceptance Criteria

- `exports.foo = ...` and `module.exports.foo = ...` report `foo`.
- Top-level shorthand and named keys in `module.exports = { ... }` are reported.
- Comments, strings, computed keys, and statically unresolved spreads do not report false exports.
- Mixed ESM/CommonJS input is stable and deduplicated in both parsing modes.

### REQ-exports-003

The TypeScript/JavaScript relative export resolver SHALL resolve extensionless
module JavaScript file and directory-index targets without changing its existing
one-level relative traversal boundary.

Acceptance Criteria

- An extensionless export-star target resolves sibling `.mjs` and `.cjs` files.
- Directory targets resolve `index.mjs` and `index.cjs` alongside existing index variants.
- Regex and AST parse modes return the same ordered, deduplicated public names.
- Non-relative, unresolved, and unreadable targets retain their existing best-effort behavior.

### REQ-exports-004

The static CommonJS scanner SHALL preserve every statically named module export
without reporting assignment-like text from non-module scopes or literals.

Acceptance Criteria

- Chained property assignments report each exported name in source order.
- Function-like local `exports` or `module` aliases do not create module exports.
- Regular-expression literals cannot create property exports or corrupt object scanning.
- Type-level scans preserve local and inline classes exported through CommonJS.
- Regex and AST modes remain ordered, deduplicated, and compatible with ESM.

### REQ-exports-005

Snapshot export extraction SHALL parse caller-supplied source content without reopening logical
paths or resolving TypeScript wildcard imports through ambient filesystem authority.

Acceptance Criteria

- The module-internal `get_exported_symbols_from_content` entry point accepts logical path,
  caller-supplied UTF-8 text, export level, and parse mode.
- The logical path selects the language and type-filter context but is never opened.
- Regex and AST TypeScript supplied-content paths pass no wildcard resolver, so ambient sibling or
  index files cannot contribute symbols.
- Local exports present in the supplied text retain normal ordering, deduplication, parse-mode, and
  export-level behavior.

### REQ-exports-006

TypeScript and Erlang export extraction SHALL recognize their supported public declaration forms
consistently in regex and AST modes without introducing phantom symbols.

Acceptance Criteria

- TypeScript recognizes supported declaration, default, named, alias, and relative re-export forms
  with stable ordered deduplication.
- Erlang recognizes exported functions and types with arity and attribute formatting variants.
- Comments, strings, private/local declarations, unresolved imports, and malformed partial input do
  not create phantom exports.
- Regex and AST fixtures agree where both modes support the construct and retain documented
  best-effort fallback.


### REQ-exports-007

Extraction SHALL report a scan that unioned both sides of a conflict hunk as conflicted.

Acceptance Criteria
- The result carries which side contributed which symbols, so a diagnostic can name the mechanism rather than announce that markers exist.
- A conflicted scan is never returned as an ordinary symbol list.
- Detection requires declarations on BOTH sides, so a complete conflict triple inside a string literal does not qualify.

### REQ-exports-008

An entry point that derives exports without stating the surface SHALL warn against new use.

Acceptance Criteria
- The convenience wrappers that hard-code export level and parse mode are documented as unsafe for new callers, naming the defect they caused.
- Production code derives exports from the configured surface instead.

### REQ-exports-009

Ruby visibility SHALL survive block forms that do not begin a line.

Acceptance Criteria
- A method below `private` is never reported as an export, whether it precedes or follows an assignment-form multi-line conditional.
- Documenting such a method is an orphan error rather than an accepted export, so silencing the warning cannot publish a private method as contract.
- A statement-form conditional, which never desynced the visibility stack, behaves exactly as before.
- Public methods above `private` continue to be extracted.

### REQ-exports-010

An export scan SHALL classify a path that is a directory as its own outcome, never as an unreadable file.

Acceptance Criteria
- Scanning a directory returns a distinct directory outcome, decided before any attempt to read the path as text.
- A directory outcome is never reported as unreadable, so a caller cannot confuse "this is not a file" with "this file could not be read".
- The plain-vector entry points return an empty vector for a directory, so callers that do not inspect the outcome are unaffected.
- The predicate that decides whether a `files:` entry is a directory is shared by every command that asks the question, so a directory cannot be classified one way by one command and differently by another.

### REQ-exports-011

Export extraction SHALL read source files and the TypeScript files it follows for re-exports only through the bounded project read of `util` (REQ-util-003), with a bound of 8 MiB. A read refused there, because the file leaves the project through a symbolic link, is a dangling link, is not a regular file, or is larger than the bound, SHALL be handled as that read's other read errors are, with a message that names the path and the reason, and SHALL never wait on the file or read past the bound.

Acceptance Criteria
- With a source file a spec lists linked to a file outside the project, `check` does not read that file's exports.
- `tests/integration/project_reads.rs` `no_project_file_is_read_outside_the_bounded_read` finds no direct file read in this module's non-test source outside the allowed list

### REQ-exports-012

Export extraction SHALL report the public top-level declarations of a GDScript file.

Acceptance Criteria
- `class_name`, `signal`, `func`, `static func`, named `enum`, `const`, `var`, `static var` and inner `class` names are reported, with or without annotations.
- Names starting with an underscore, inner-class members, enum values, and text inside comments or strings are not reported.
- At export level `type`, only `class_name`, inner `class` and named `enum` names are reported.

### REQ-exports-013

Export extraction SHALL report the public top-level declarations of a Corvid file.

Acceptance Criteria
- `pub fn`, `pub struct`, `pub enum` and `pub effect` names are reported.
- Declarations without `pub`, fields, methods, variants, effect ops, and text inside comments, strings or byte literals are not reported.
- At export level `type`, only `pub struct`, `pub enum` and `pub effect` names are reported.
