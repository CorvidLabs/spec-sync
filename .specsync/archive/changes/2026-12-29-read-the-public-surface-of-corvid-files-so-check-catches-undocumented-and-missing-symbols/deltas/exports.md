---
change: read-the-public-surface-of-corvid-files-so-check-catches-undocumented-and-missing-symbols
artifact: delta
module: exports
---

## ADDED

### REQUIREMENT REQ-exports-013

Export extraction SHALL report the public top-level declarations of a Corvid file.

Acceptance Criteria
- `pub fn`, `pub struct`, `pub enum` and `pub effect` names are reported.
- Declarations without `pub`, fields, methods, variants, effect ops, and text inside comments, strings or byte literals are not reported.
- At export level `type`, only `pub struct`, `pub enum` and `pub effect` names are reported.

## MODIFIED

### SPEC SECTION Purpose

Language-aware export extraction from source files. Auto-detects the programming language from file extension and extracts public/exported symbol names using regex-based parsing or tree-sitter AST analysis. Supports 35 languages: TypeScript/JS, Rust, Go, Python, Swift, Kotlin, Java, C#, Dart, PHP, Ruby, YAML, C, C++, Scala, Crystal, Nim, Erlang, Elixir, Perl, Lisp (Common Lisp/Scheme/Emacs Lisp), Haskell, Lua, R, OCaml, Groovy, F#, Clojure, D, Objective-C, Bash, PowerShell, Vala, GDScript, and Corvid.

### SPEC SECTION Public API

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
