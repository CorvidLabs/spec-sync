---
change: let-an-added-section-fill-in-untouched-scaffold-text-and-refuse-every-written-one-at-approval
artifact: delta
module: generator
---

## ADDED

### REQUIREMENT REQ-generator-scaffold-text-001

The generator SHALL say whether a spec section still holds exactly what a built-in template writes under that heading, or nothing. A generated export table in front of that text SHALL count as template text only while every row keeps its placeholder description. Any other difference SHALL make it somebody's text.

Acceptance Criteria

- Every section of every built-in language template is recognized, with LF and with CRLF line endings.
- One edited word, one added line, or one described export makes the section no longer template text.
- Template text under a different heading is not recognized.

## MODIFIED

### SPEC SECTION Public API

**Exported Functions**

| Function | Parameters | Returns | Description |
|----------|-----------|---------|-------------|
| `generate_specs_for_unspecced_modules_retained` | `project, root, report, config, progress` | `Result<GenerationOutcome, String>` | Generate CLI scaffolds through one retained project-root capability |
| `generate_specs_for_unspecced_modules` | `root, report, config` | `GenerationOutcome` | Generate local template specs for all unspecced modules with progress output |
| `generate_specs_for_unspecced_modules_paths` | `root, report, config` | `GenerationOutcome` | Generate local template specs without progress output for JSON/MCP callers |
| `generate_companion_files_for_spec` | `root, spec_dir, module_name, design_enabled` | `()` | Generate companion files (tasks.md, context.md, requirements.md, testing.md, and design.md if enabled) alongside a spec |
| `find_files_for_module` | `root, module_name, config` | `Vec<String>` | Confined source selection: authoritative explicit definitions, named directories, then flat or exact file matches; files another spec already lists in `files:` are never claimed outside explicit `config.modules` mappings |
| `find_module_source_files` | `dir: &Path, config: &SpecSyncConfig, root: &Path` | `Vec<String>` | Source files beneath a module directory, honoring configured extensions and exclusions; shared with spec validation so a directory in `files:` is corrected with exactly what generation would have written |
| `generated_context_scaffold` | `module: &str` | `String` | The exact context companion this module would generate for `module`, with the `{module}` placeholder expanded; the single definition of what an unwritten scaffold looks like, so callers distinguishing recorded knowledge from an untouched template compare against real generated text rather than a placeholder that can never match |
| `is_scaffold_section` | `section: &str, body: &str` | `bool` | Whether a spec section still holds exactly what a built-in template writes under that heading, or nothing; a generated export table counts only while every row keeps its placeholder description (REQ-generator-scaffold-text-001) |
| `find_single_source_fallback` | `root, config` | `Option<String>` | The only distinct eligible file across confined exact-file/directory selections; overlap is deduplicated and zero, multiple, owned or inconclusive candidates return `None` |
| `find_new_module_sources` | `root: &Path, module_name: &str, config: &SpecSyncConfig` | `Vec<String>` | Root-relative creation sources with explicit mappings, combined directory/flat name matches and unambiguous fallback |
| `module_spec_filename` | `module: &str` | `String` | Crate-private shared leaf filename for writing and recognizing scoped module specs |
| `generate_spec` | `module_name, source_files, root, specs_dir` | `String` | Generate a spec from a template (custom or language-aware default) |
| `generate_spec_from_custom_template` | `template_dir, module_name, source_files, root` | `String` | Generate a spec using files from a custom template directory |
| `check_template_dir` | `template_dir` | `Result<(), String>` | Check every template file `scaffold --template` would read, through the typed-path read, before anything is written; a FIFO, a device or a file over the bound is refused with the path and the reason (REQ-cmd-scaffold-009) |
| `generate_companion_files_from_template` | `root, spec_dir, module_name, template_dir, design_enabled` | `()` | Generate companion files from a custom template directory with fallback to defaults; creates design.md only when `design_enabled` is true |
| `create_spec_file` | `root, spec_file, content` | `io::Result<()>` | Create a new spec file through `util::create_project_file`; used by `new`, `scaffold`, `add-spec`, the wizard and `import`. A file already there, a dangling link and a path that leaves the project are errors (REQ-generator-010) |
| `collect_exports_for_files` | `root, source_files` | `Vec<String>` | Collect exported symbols across the given source files |
| `populate_public_api_table` | `spec, exports` | `String` | Insert or refresh a Public API table from discovered export names |
| `confined_generation_path` | `path: &Path, label: &str` | `Result<PathBuf, String>` | Refuse absolute and parent-directory destinations so generate/scaffold writes stay under the retained root |

**Exported Types**

| Type | Description |
|------|-------------|
| `GenerationOutcome` | Deterministic generation result: generated count, relative generated paths, and modules skipped because no source files were found |
