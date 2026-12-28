---
module: exports
version: 17
status: stable
files:
  - src/exports/mod.rs
  - src/exports/typescript.rs
  - src/exports/python.rs
  - src/exports/rust_lang.rs
  - src/exports/go.rs
  - src/exports/java.rs
  - src/exports/kotlin.rs
  - src/exports/swift.rs
  - src/exports/dart.rs
  - src/exports/csharp.rs
  - src/exports/php.rs
  - src/exports/ruby.rs
  - src/exports/yaml.rs
  - src/exports/c.rs
  - src/exports/cpp.rs
  - src/exports/scala.rs
  - src/exports/crystal.rs
  - src/exports/nim.rs
  - src/exports/erlang.rs
  - src/exports/elixir.rs
  - src/exports/perl.rs
  - src/exports/lisp.rs
  - src/exports/ast/mod.rs
  - src/exports/ast/typescript.rs
  - src/exports/ast/python.rs
  - src/exports/ast/rust_lang.rs
  - src/exports/ast/c.rs
  - src/exports/ast/cpp.rs
  - src/exports/ast/scala.rs
  - src/exports/ast/erlang.rs
  - src/exports/ast/elixir.rs
  - src/exports/ast/perl.rs
  - src/exports/ast/lisp.rs
  - src/exports/ast/tests.rs
  - src/exports/haskell.rs
  - src/exports/lua.rs
  - src/exports/r.rs
  - src/exports/ocaml.rs
  - src/exports/groovy.rs
  - src/exports/fsharp.rs
  - src/exports/clojure.rs
  - src/exports/d.rs
  - src/exports/objective_c.rs
  - src/exports/bash.rs
  - src/exports/powershell.rs
  - src/exports/vala.rs
  - src/exports/gdscript.rs
  - src/exports/corvid.rs
db_tables: []
tracks: [60]
depends_on:
  - specs/types/types.spec.md
  - specs/util/util.spec.md
---

# Exports

## Purpose

Language-aware export extraction from source files. Auto-detects the programming language from file extension and extracts public/exported symbol names using regex-based parsing or tree-sitter AST analysis. Supports 35 languages: TypeScript/JS, Rust, Go, Python, Swift, Kotlin, Java, C#, Dart, PHP, Ruby, YAML, C, C++, Scala, Crystal, Nim, Erlang, Elixir, Perl, Lisp (Common Lisp/Scheme/Emacs Lisp), Haskell, Lua, R, OCaml, Groovy, F#, Clojure, D, Objective-C, Bash, PowerShell, Vala, GDScript, and Corvid.

## Public API

### Exported Functions

| Function | Parameters | Returns | Description |
|----------|-----------|---------|-------------|
| `get_exported_symbols` | `root: &Path, file_path: &Path` | `Vec<String>` | Extract exported symbol names from a source file, auto-detecting language from extension |
| `get_exported_symbols_with_level` | `root: &Path, file_path: &Path, level: ExportLevel` | `Vec<String>` | Extract exports with configurable granularity — Type (declarations only) or Member (all symbols) |
| `is_test_file` | `file_path: &Path, root: &Path` | `bool` | Check if a file is a test file by filename convention or a test directory *within `root`*; the directory check is bounded to project-relative components so ancestors above `root` (e.g. a parent dir named `spec`/`test`) do not misclassify ordinary sources |
| `is_source_file` | `file_path: &Path` | `bool` | Check if a file extension belongs to a supported source language |
| `has_extension` | `file_path: &Path, extensions: &[String]` | `bool` | Check if file matches specific extensions, or any supported language if extensions is empty |
| `extract_exports` | `content: &str` | `Vec<String>` | Per-language backend function that parses source text and returns exported symbol names (one per backend file) |
| `extract_exports_with_resolver` | `content: &str, resolver: Option<&ImportResolver>` | `Vec<String>` | TypeScript-specific: extract exports with optional wildcard re-export resolution via file resolver callback |
| `get_exported_symbols_full` | `root: &Path, file_path: &Path, level: ExportLevel, parse_mode: ParseMode` | `Vec<String>` | Extract exports with full control over granularity and parse mode (Regex or Ast); a read/parse failure or unsupported language yields an empty vector |
| `scan_exported_symbols` | `root: &Path, file_path: &Path` | `ExportScan` | Like `get_exported_symbols` but returns an `ExportScan`, distinguishing a genuine empty result from an unreadable/unsupported file |
| `scan_exported_symbols_full` | `root: &Path, file_path: &Path, level: ExportLevel, parse_mode: ParseMode` | `ExportScan` | Like `get_exported_symbols_full` but returns an `ExportScan` so gating callers (`diff`, `score`) can tell a failure from genuine emptiness |
| `files_entry_is_directory` | `path: &Path` | `bool` | Whether a `files:` entry names a directory rather than a file. The single place that question is answered, asked *before* any read attempt so a directory is classified as its own outcome instead of surfacing as a failed read |
| `describe` | `&self` | `String` | `ConflictedExtraction` method: one-line diagnostic naming both conflict-marker labels and a sample of the symbols each side contributed |

### Exported Types

| Type | Description |
|------|-------------|
| `ExportScan` | Outcome of an extraction attempt: `Parsed(Vec<String>)` (recognized language, read + parsed — the vec may be empty, meaning genuinely no exports), `UnknownLanguage` (extension not a source language, e.g. a `.md`/`.sql` file — not a failure), `Unreadable` (missing / permission-denied / non-UTF-8 — exports unknown), `Directory` (the path names a directory, so there is no file to read — distinct from `Unreadable`, which means a file that could not be read), or `Conflicted(ConflictedExtraction)` (an unresolved merge conflict whose two sides each contributed symbols, so the list is the union of two trees and describes source that does not exist). Lets gating callers avoid treating an unreadable or conflicted file as export-free. |
| `ConflictedExtraction` | Evidence for `ExportScan::Conflicted` — `ours_label`/`theirs_label` from the hunk's markers and `ours_only`/`theirs_only`, the symbols that survive resolving to exactly one side. `describe()` renders a one-line account naming both sides and a sample of each side's symbols. |

### Exported Modules

| Module | Source | Description |
|--------|--------|-------------|
| `ast` | `src/exports/mod.rs` | Tree-sitter based AST export extraction backends |

### Exported AST Sub-modules

Tree-sitter based export extraction backends for TypeScript, Python, Rust, C, C++, Scala, Erlang, Elixir, Perl, and Lisp (Common Lisp/Scheme/Emacs Lisp). Used when `ParseMode::Ast` is selected. Falls back to regex extraction for unsupported languages (Nim, Crystal — no published tree-sitter grammar) or when AST parsing returns nothing.

| Sub-module | File | Description |
|------------|------|-------------|
| `typescript` | `ast/typescript.rs` | Tree-sitter based TypeScript/JS export extraction with wildcard resolver support |
| `python` | `ast/python.rs` | Tree-sitter based Python export extraction using `__all__` and top-level definitions |
| `rust_lang` | `ast/rust_lang.rs` | Tree-sitter based Rust `pub` and `pub(crate)` item extraction |
| `c` | `ast/c.rs` | Tree-sitter based C export extraction: top-level struct/union/enum names and non-static function definitions/declarations |
| `cpp` | `ast/cpp.rs` | Tree-sitter based C++ export extraction: class/struct/union/enum/namespace names (including nested types) and non-static, non-private/protected functions and methods |
| `scala` | `ast/scala.rs` | Tree-sitter based Scala export extraction: class/object/trait/def/val/var declarations excluding `private`/`protected` |
| `erlang` | `ast/erlang.rs` | Tree-sitter based Erlang export extraction: function names listed in `-export([...])` attributes |
| `elixir` | `ast/elixir.rs` | Tree-sitter based Elixir export extraction: `defmodule`/`def`/`defmacro` excluding `defp`/`defmacrop` |
| `perl` | `ast/perl.rs` | Tree-sitter based Perl export extraction: all `sub` declarations |
| `lisp` | `ast/lisp.rs` | Tree-sitter based Lisp export extraction across three dialects (Common Lisp, Scheme, Emacs Lisp, dispatched by file extension): `defun`/`defmacro`/`defvar`/`defparameter` forms |

### Language Backend Functions

Each language backend exposes a single `extract_exports(content: &str) -> Vec<String>` function that parses source code and returns exported symbol names. These are internal to the exports module (not re-exported) and called by `get_exported_symbols`.

| Backend | File | Extraction Strategy |
|---------|------|-------------------|
| TypeScript/JS | `typescript.rs` | `export function/class/interface/type/const/enum`, re-exports (`export { }`, `export type { }`), wildcard re-exports (`export * from`, `export * as Ns from`), default exports (`export default class/function`), and CommonJS-style `export = Name`; with `as` alias support; strips `//` and `/* */` comments |
| Python | `python.rs` | Uses `__all__` list if present; otherwise top-level `def`/`class`/`async def` not prefixed with `_` |
| Rust | `rust_lang.rs` | `pub` and `pub(crate)` fn/struct/enum/trait/type/const/static/mod including async/unsafe and re-exports; excludes narrower `pub(super)`, `pub(self)`, and `pub(in path::to::mod)`; strips comments |
| Go | `go.rs` | Top-level `func/type/var/const` starting with uppercase letter; also exported methods `func (receiver) Name()`; strips comments |
| Java | `java.rs` | `public class/interface/enum/record/@interface` types and `public` methods/fields; handles `static`, `final`, `abstract`, `sealed` modifiers |
| Kotlin | `kotlin.rs` | Top-level and public type-member `fun/class/object/interface/typealias/val/var` declarations unless marked `private`/`internal`/`protected`; handles flexible modifier ordering, same-line annotations, `value class`, `expect`/`actual`, and common function modifiers |
| Swift | `swift.rs` | `public`/`open` declarations: `func/class/struct/enum/protocol/typealias/var/let/actor`; detects `public init` and `public subscript` separately; recognizes that protocol requirements and `public extension` members don't repeat the container's access keyword — scans protocol/extension/enum bodies (associatedtype, subscript, func, var/let, `case` lines) at brace-depth 0, descending past nested blocks without scanning inside them; handles `static class func` |
| Dart | `dart.rs` | `class/mixin/enum/extension/typedef` types, `final`/`const` declarations, top-level functions; excludes `_`-prefixed private identifiers |
| C# | `csharp.rs` | `public class/struct/interface/enum/record/delegate` types and `public` members; handles `static`, `partial`, `sealed`, `abstract`, `virtual`, `override`, `async` modifiers |
| PHP | `php.rs` | `class/interface/trait/enum` types (always public); `public`/unqualified `function` and `const` declarations; skips `private`/`protected` members and `__` magic methods; handles `abstract`, `final`, `readonly`, `static` modifiers; strips `//`, `/* */`, and `#` comments |
| Ruby | `ruby.rs` | `class`/`module` declarations; top-level `def` (always public); class methods with visibility tracking (`public`→`private`→`protected`→`public` toggles); `CONSTANT` assignments; `attr_accessor`/`attr_reader`/`attr_writer` symbols; skips `_`-prefixed names and `initialize`; strips `#` and `=begin/=end` comments |
| YAML | `yaml.rs` | Top-level mapping keys from `.yaml`/`.yml` files; named entries under well-known parent keys (e.g., `jobs.test`, `services.web`); YAML anchors (`&name`) |
| C | `c.rs` | Top-level `struct/union/enum` names and non-`static` function definitions/declarations; strips comments |
| C++ | `cpp.rs` | `class/struct/union/enum/namespace` names plus methods declared under a `public:` section (class defaults private, struct defaults public), excluding `static`/`private:`/`protected:`; strips comments |
| Scala | `scala.rs` | `class/object/trait/def/val/var` declarations at any nesting depth (line-based scan), excluding lines starting with `private`/`protected`; strips comments |
| Crystal | `crystal.rs` | `class/module/struct/enum/def/alias` declarations, public by default (no access keyword required) |
| Nim | `nim.rs` | Exported symbols use Nim's explicit `*` suffix convention, e.g. `proc foo*(...)`, `type Bar* = ...` |
| Erlang | `erlang.rs` | Function names listed in one or more `-export([name/arity, ...])` attributes only — not every defined function, just the declared export list |
| Elixir | `elixir.rs` | `defmodule`/`def`/`defmacro` declarations, excluding `defp`/`defmacrop` |
| Perl | `perl.rs` | Every `sub` declaration (Perl has no built-in per-sub privacy convention) |
| Lisp | `lisp.rs` | `defun`/`defmacro`/`defvar`/`defparameter` forms, shared across three dialects dispatched by extension: Common Lisp (`.lisp`/`.lsp`), Scheme (`.scm`), Emacs Lisp (`.el`) |
| Haskell | `haskell.rs` | Explicit module export list `module Foo (bar, Baz(..)) where` takes precedence when present; with no export list, every top-level `data/newtype/type/class/instance` and function binding is exported (Haskell's actual "no list = everything public" rule); character-literal-aware comment/string stripping so a quote inside `'"'` doesn't desync the scanner |
| Lua | `lua.rs` | Detects the idiomatic `local M = {}` ... `function M.foo()` / `M.foo = function()` ... `return M` module-table pattern; also supports bare top-level `function foo()` scripts and the anonymous `return { key = val }` table idiom (brace-depth aware so nested table values aren't leaked as top-level exports); strips `--`/`--[[ ]]` comments and `[[ ]]` long-bracket strings |
| R | `r.rs` | roxygen2 `#' @export` tags (column-0 anchored) take precedence when present; falls back to top-level `name <- function(...)` / `name = function(...)` / `name <- \(...)` not prefixed with `.` (R's internal-symbol convention) |
| OCaml | `ocaml.rs` | Top-level `let`/`let rec`/`and`/`type`/`module`/`exception` bindings, public by default (mirrors OCaml's real rule: with no `.mli` signature file, everything in the `.ml` is public); comment stripping preserves column-0 position so a same-line leading comment doesn't hide the declaration that follows it |
| Groovy | `groovy.rs` | `class/interface/trait/enum` types and `def`/typed methods, public by default (Groovy's actual default, unlike Java's package-private default) unless marked `private`/`protected`; brace-depth scope tracking (annotation-aware) so method-local variables aren't leaked as class members |
| F# | `fsharp.rs` | `let`/`let rec`/`and`/`type`/`module` bindings, public by default, excluding those marked `private` |
| Clojure | `clojure.rs` | `defn`/`def`/`defrecord`/`deftype`/`defprotocol`/`defmacro` forms, excluding `defn-`/`def-` (Clojure's trailing-dash private convention) and `^:private`-tagged forms |
| D | `d.rs` | `class/struct/interface/enum` types and functions, public by default (D's actual module-scope default) unless marked `private`/`protected`/`package` |
| Objective-C | `objective_c.rs` | `@interface`/`@implementation`/`@protocol` class and protocol names plus `-`/`+` method signatures within `@implementation`/`@protocol` blocks; best-effort approximation since Objective-C has no private-method keyword (real visibility is header-vs-implementation architecture, not scanned here) |
| Bash | `bash.rs` | `export -f name` statements (if any exist) are the authoritative export list; otherwise every `function name`/`name()` declaration not prefixed with `_` |
| PowerShell | `powershell.rs` | `Export-ModuleMember -Function ...` statements (if any exist) are the authoritative export list; otherwise every `function Verb-Noun { ... }` declaration |
| Vala | `vala.rs` | `public class/struct/interface/enum/delegate` types and `public` methods/auto-properties, excluding `private`/`protected`/`internal` |
| GDScript | `gdscript.rs` | Top-level `class_name`/`signal`/`func`/`static func`/named `enum`/`const`/`var`/`static var` and inner `class` names, with or without annotations, not prefixed with `_`; inner-class members and enum values are not reported |
| Corvid | `corvid.rs` | Top-level `pub fn`/`pub struct`/`pub enum`/`pub effect` names; fields, methods, variants and effect ops are not reported |

## Invariants

1. Language detection is purely extension-based — no content inspection needed
2. Symbols are deduplicated while preserving order
3. Unreadable files or unknown extensions return an empty vector (never panic)
4. `has_extension` with an empty extensions list delegates to `is_source_file` (matches all supported languages)
5. Test file detection uses language-specific patterns (e.g. `.test.ts`, `_test.go`, `Test.java`)
6. Each language backend uses `LazyLock<Regex>` for compiled patterns — compiled once, reused across calls
7. TypeScript backend handles `export function/class/type/const/enum/interface`, re-exports, wildcard re-exports (`export * from`), namespace re-exports (`export * as Ns from`), default exports, and CommonJS-style `export = Name`
7a. Wildcard `export * from './module'` is resolved via `resolve_ts_import` which tries .ts/.tsx/.js/.jsx/.mts/.cts extensions and /index.ts etc.
7b. Wildcard resolution is one level deep — resolved modules are parsed without a resolver to avoid infinite loops
7c. `export * as Ns from './module'` emits the namespace name (Ns) as the export, not the individual symbols
7d. Without a resolver (e.g. in unit tests), wildcard `export *` lines are silently skipped
7e. TypeScript Unicode escapes in supported declaration, alias, default, `export =`, and relative
    re-export names decode to one stable identity; malformed escapes do not create symbols.
8. Rust backends extract plain `pub` and crate-visible `pub(crate)` declarations and re-exports across every listed source file; narrower `pub(super)`, `pub(self)`, and `pub(in path::to::mod)` remain excluded
9. Go backend extracts uppercase (exported) identifiers and methods
10. Python backend uses `__all__` if present, otherwise top-level non-underscore `def/class`
11. Swift backend distinguishes `public` and `open` visibility (both are exported)
12. Kotlin treats everything as public by default unless marked `private`/`internal`/`protected`
13. Dart treats everything as public by default unless prefixed with `_`
14. Java and C# backends require explicit `public` keyword for exports
15. All backends strip single-line (`//`) and multi-line (`/* */`) comments before extraction (except Python which doesn't use this pattern)
16. Go backend deduplicates methods that might also match top-level declarations
17. PHP backend treats types (class/interface/trait/enum) as always public; methods and constants require `public` or unqualified visibility; `private`/`protected` are excluded; magic methods (`__construct`, `__toString`, etc.) are excluded
18. Ruby backend tracks visibility state via `public`/`private`/`protected` toggle statements; defaults to public; `initialize` is excluded; `_`-prefixed names are excluded; `attr_accessor`/`attr_reader`/`attr_writer` emit attribute names as symbols
19. YAML backend extracts top-level mapping keys, named entries under well-known parent keys (any indentation level), and anchors; no test file patterns (YAML files are not test files)
20. `get_exported_symbols_from_content` treats `file_path` only as language/type context, parses the
    supplied snapshot text, never reopens the path, and disables TypeScript wildcard-import
    resolution so a retained snapshot cannot regain ambient filesystem authority
21. Erlang regex and AST backends emit canonical `name/arity` identities for functions and types,
    preserve overloaded arities, derive `export_all` arity from balanced forms, and skip incomplete
    or macro-placeholder attributes.
22. Every scan is checked for conflicted extraction before it is returned, so the guard covers
    `scan_exported_symbols_full` (path-based) and the snapshot entry points alike — they share the
    same internal choke point rather than each carrying their own copy
23. `ExportScan::Conflicted` is returned only when the file has a structurally complete conflict
    hunk AND the extractor reads at least one symbol that survives resolving to `ours` but not
    `theirs`, and at least one that survives the reverse. Marker *shape* is never sufficient: a
    complete triple quoted inside a string literal yields identical symbols on both reconstructions
    (the backends blank string literals before matching), so it is not reported
24. The conflict check asks the extractor, not the bytes, which makes it correct for all 30+
    regex-only backends without a lexer: whatever a backend chooses to ignore, it ignores
    identically on the raw text and on both reconstructions
25. Every read of a project file here, source files and the TypeScript files it follows for re-exports (8 MiB), the re-exports only beneath the root, goes through the bounded project read of `util`. A link that leaves the project, a dangling link, a file that is not regular and a file over its bound are refused and handled as that read's other read errors are, so nothing here waits on a FIFO or a device or reads past its bound (REQ-exports-011).

## Behavioral Examples

### Scenario: Extract TypeScript exports

- **Given** a `.ts` file containing `export function authenticate(token: string): User`
- **When** `get_exported_symbols(path)` is called
- **Then** includes "authenticate" in the returned vector

### Scenario: Extract Rust pub items

- **Given** a `.rs` file containing `pub fn validate_spec(...)`
- **When** `get_exported_symbols(path)` is called
- **Then** includes "validate_spec" in the returned vector

### Scenario: Unsupported file type

- **Given** an unsupported file (e.g., `.txt`)
- **When** `get_exported_symbols(path)` is called
- **Then** returns an empty vector

### Scenario: Extract PHP exports with visibility

- **Given** a `.php` file with a `class AuthService` containing `public function validate()`, `private function internalCheck()`, and `public const DEFAULT_TTL`
- **When** `get_exported_symbols(path)` is called
- **Then** includes "AuthService", "validate", "DEFAULT_TTL" but not "internalCheck"

### Scenario: Ruby visibility toggles

- **Given** a `.rb` file with `class Foo` containing `def public_method` then `private` then `def secret_method`
- **When** `get_exported_symbols(path)` is called
- **Then** includes "Foo" and "public_method" but not "secret_method"

### Scenario: Python __all__ takes precedence

- **Given** a `.py` file with `__all__ = ["create_auth", "AuthService"]` and additional top-level functions
- **When** `get_exported_symbols(path)` is called
- **Then** returns only the symbols listed in `__all__`, not all top-level definitions

### Scenario: Go uppercase convention

- **Given** a `.go` file with `func CreateAuth()` and `func privateHelper()`
- **When** `get_exported_symbols(path)` is called
- **Then** includes "CreateAuth" but not "privateHelper"

### Scenario: Kotlin default visibility

- **Given** a `.kt` file with `fun publicFun()` and `private fun privateFun()`
- **When** `get_exported_symbols(path)` is called
- **Then** includes "publicFun" (public by default) but not "privateFun"

### Scenario: TypeScript re-exports with aliases

- **Given** a `.ts` file with `export { Foo as Bar }`
- **When** `get_exported_symbols(path)` is called
- **Then** includes "Bar" (the alias), not "Foo"

### Scenario: Wildcard re-export from barrel file

- **Given** a `.ts` barrel file containing `export * from './helpers'` and `helpers.ts` exports `helperA` and `helperB`
- **When** `get_exported_symbols(barrel_path)` is called
- **Then** includes "helperA" and "helperB" (resolved via `resolve_ts_import`)

### Scenario: Namespace re-export

- **Given** a `.ts` file containing `export * as Utils from './utils'`
- **When** `get_exported_symbols(path)` is called
- **Then** includes "Utils" (the namespace name), not the individual exports from `./utils`

### Scenario: Default export

- **Given** a `.ts` file containing `export default class MyApp {}`
- **When** `get_exported_symbols(path)` is called
- **Then** includes "MyApp"

### Scenario: CommonJS-style export

- **Given** a `.ts` file containing `class AuthService {}` and `export = AuthService`
- **When** `get_exported_symbols(path)` is called
- **Then** includes "AuthService"

### Scenario: Wildcard resolution is one level deep

- **Given** `top.ts` has `export * from './middle'` and `middle.ts` has `export * from './bottom'`
- **When** `get_exported_symbols(top_path)` is called
- **Then** includes symbols directly exported by `middle.ts` but NOT symbols from `bottom.ts` (no recursive resolution)

### Scenario: Comments are stripped before extraction

- **Given** a `.ts` file with `// export function notExported()` inside a comment
- **When** `get_exported_symbols(path)` is called
- **Then** does not include "notExported"

### Scenario: Test file detection

- **Given** a file named `auth.test.ts`
- **When** `is_test_file(path, root)` is called
- **Then** returns `true`

### Scenario: Test-named ancestor above the project root

- **Given** a project at `/home/user/spec/proj` with source `/home/user/spec/proj/src/app.ts`
- **When** `is_test_file(path, root)` is called with `root = /home/user/spec/proj`
- **Then** returns `false` — the `spec` component is above `root` and is not a project test directory

### Scenario: Extract exports from a retained TypeScript snapshot

- **Given** supplied barrel text exports a local name and contains `export * from './ambient'`,
  while an ambient sibling file exists at the logical path
- **When** `get_exported_symbols_from_content(path, content, ...)` is called
- **Then** the local supplied-content export is returned, the wildcard target is not opened, and no
  symbol from the ambient sibling is returned

### Scenario: Unresolved conflict makes extraction report the union of two trees

- **Given** a `.rs` file with `pub fn sub` on the `HEAD` side of a conflict hunk and `pub fn mul` on
  the incoming side
- **When** `scan_exported_symbols_full(path, ...)` is called
- **Then** `ExportScan::Conflicted` is returned naming both labels, `sub` as ours-only and `mul` as
  theirs-only — never `Parsed(["add", "sub", "mul"])`, which is the API of no tree that exists

### Scenario: A conflict triple quoted inside a string literal is not a conflict

- **Given** a `.rs` test fixture holding a complete conflict triple with `pub fn` on both sides
  inside a raw string literal
- **When** `scan_exported_symbols_full(path, ...)` is called
- **Then** `ExportScan::Parsed` is returned: the backend blanks string literals, so both
  reconstructions extract the same symbols and no side-exclusive symbol exists

## Error Cases

| Condition | Behavior |
|-----------|----------|
| File cannot be read | Returns empty vector |
| Unknown file extension | Returns empty vector |
| File has no exports | Returns empty vector |
| Binary or non-text file | Returns empty vector (read_to_string fails gracefully) |
| Supplied TypeScript snapshot contains a wildcard re-export | Parses supplied text but skips ambient wildcard resolution |
| Unresolved merge conflict contributing symbols on both sides | Returns `ExportScan::Conflicted`; the plain-vector entry points return an empty vector rather than the union |
| A project file this module reads leaves the project through a link, dangles, is not a regular file, or is over its bound | Refused without waiting or reading past the bound, and handled like that read's other read errors |

## Dependencies

**Consumes**

| Module | What is used |
|--------|-------------|
| types | `Language` enum for extension-to-language mapping |
| merge | `conflict_hunks`, `conflict_free_side`, `ConflictSide` to decide whether a scan unioned both sides of a conflict |

**Consumed By**

| Module | What is used |
|--------|-------------|
| validator | `get_exported_symbols`, `get_exported_symbols_from_content`, `has_extension`, `is_test_file` |
| scoring | `get_exported_symbols` |
| generator | `has_extension`, `is_test_file` |
| config | `has_extension` |

**Frontmatter Synchronization**

Implementation SHALL add `specs/util/util.spec.md` to `depends_on`. The apparent `config` import was test-fixture
text and is intentionally excluded by code-only Rust dependency extraction.

## Change Log

| Date | Change |
|------|--------|
| 2026-10-10 | Add `exports.3md` beside the spec. The first plane is context and later planes are lessons. `context.md` stays. |
| 2026-08-14 | Issue #578: add `ExportScan::Conflicted` and `ConflictedExtraction`; every scan now reports when extraction unioned both sides of an unresolved merge conflict instead of returning that union as the file's API |
| 2026-07-22 | v9 / CHG-0063: add module-internal supplied-content extraction that never reopens source paths or resolves TypeScript wildcards through ambient paths |
| 2026-07-10 | v3: parse one-level nested Kotlin annotation arguments and prevent members of annotated non-public types from leaking as exports |
| 2026-07-10 | v2: support modern Android/Kotlin Multiplatform declarations (`value class`, `expect`/`actual`, `external`), same-line annotations, and flexible modifier ordering |
| 2026-07-10 | v2: keep the optional real-world Swift verification test warning-free under current stable Clippy |
| 2026-03-25 | Initial spec |
| 2026-03-28 | Document get_exported_symbols_with_level |
| 2026-03-29 | Add PHP and Ruby language support |
| 2026-04-12 | Add YAML language support (yaml.rs) |
| 2026-07-09 | Add AST parse mode support for C, C++, Scala, Erlang, Elixir, Perl, and Lisp (Common Lisp/Scheme/Emacs Lisp) |
| 2026-07-09 | Filter Rust `pub(crate)`/`pub(super)`/`pub(self)`/`pub(in path)` from exports; add TypeScript `export = Name` support |
| 2026-07-11 | CHG-0007-harden-specsync-5-0-as-an-agent-native-secret-free-sdd-core-and-close-release-r: Harden SpecSync 5.0 as an agent-native, secret-free SDD core and close release regressions |
| 2026-07-11 | CHG-0010-canonicalize-every-specsync-5-0-contract-and-requirement: Canonicalize every SpecSync 5.0 contract and requirement |
| 2026-07-14 | CHG-0036-support-commonjs-exports-for-newly-discovered-cjs-modules-without-changing-esm: Support CommonJS exports for newly discovered .cjs modules without changing ESM behavior |
| 2026-07-14 | CHG-0037-resolve-extensionless-mjs-barrel-exports-for-newly-discovered-module-javascript: Resolve extensionless mjs barrel exports for newly discovered module JavaScript sources |
| 2026-07-14 | CHG-0038-harden-commonjs-export-extraction-and-exclude-module-javascript-tests-from-gener: Harden CommonJS export extraction and exclude module JavaScript tests from generated specs |
| 2026-07-27 | CHG-0063-close-independent-mcp-security-review-gaps-for-issue-414: Close independent MCP security review gaps for issue 414 |
| 2026-07-30 | CHG-0068-stabilize-specsync-6-0-with-a-low-churn-normal-workflow-preserved-audited-guara: Stabilize SpecSync 6.0 with one scope approval, same-PR finalization, lightweight archive CI, scoped review, and selected UX fixes |
| 2026-07-31 | CHG-0070-land-pre-6-0-product-fixes-for-hooks-init-coverage-naming-and-exit-codes: Land pre-6.0 product fixes for hooks init coverage naming and exit codes |
| 2026-08-14 | CHG-0124-a-source-file-or-spec-body-carrying-an-unresolved-merge-conflict-must-be-refused: A source file or spec body carrying an unresolved merge conflict must be refused, because extracting declarations from both sides of a hunk describes source that does not exist |
| 2026-08-15 | CHG-0128-every-command-that-derives-a-module-s-api-must-honour-the-configured-export-leve: Every command that derives a module's API must honour the configured export level and parse mode, so check, score, new, generate, scaffold and diff cannot disagree about what the API is |
| 2026-08-15 | CHG-0129-a-ruby-method-below-private-must-never-be-extracted-as-an-export-because-an-ass: A Ruby method below private must never be extracted as an export, because an assignment-form conditional desynced the visibility stack and published private methods as contract |
| 2026-08-17 | CHG-0141-a-directory-named-in-files-must-score-zero-not-eighty: A directory named in files: must score zero, not eighty |

## CommonJS Extraction

The TypeScript/JavaScript backend supplements its ESM and TypeScript `export =` handling with static CommonJS name discovery in both regex and AST modes.

- Direct `exports.foo = value` and `module.exports.foo = value` assignments report `foo`.
- Top-level shorthand, named properties, and identifier-named methods in `module.exports = { ... }` report their static keys.
- Comments, string and template literals, computed keys, and unresolved spreads never create exports.
- Mixed ESM/CommonJS names are stable and deduplicated without executing source code.

For `exports.foo = 1; module.exports = { bar, baz: value, [dynamic]: value, ...extra };`, both parsing modes report `foo`, `bar`, and `baz`, while ignoring `dynamic` and `extra` because their exported names are not statically determined.
