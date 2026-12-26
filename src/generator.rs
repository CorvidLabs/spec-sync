use crate::exports::{has_configured_extension, is_test_file};
use crate::types::{CoverageReport, Language, SpecSyncConfig};
use cap_std::fs::{Dir, OpenOptions};
use colored::Colorize;
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};

const TASKS_TEMPLATE: &str = r#"---
spec: {module}.spec.md
---

## Tasks

- [ ] Add implementation, validation, or release tasks that belong to this spec.

## Gaps

Record concrete coverage gaps or edge cases that still need tests.

## Review Sign-offs

- **Product**: pending
- **QA**: pending
- **Design**: n/a
- **Dev**: pending
"#;

const REQUIREMENTS_TEMPLATE: &str = r#"---
spec: {module}.spec.md
---

## User Stories

- As a maintainer, I want this module's contract captured clearly so changes can be reviewed against stable behavior.

## Acceptance Criteria

- Define acceptance criteria from the module's source behavior and user-facing responsibilities.

## Constraints

- Capture performance, compatibility, security, and compliance constraints that apply to this module.

## Out of Scope

- List behaviors or responsibilities intentionally handled by other modules.
"#;

/// The exact context companion this module would generate for `module`.
///
/// Callers that need to tell "this module has recorded knowledge" from "this file is still the
/// template" compare against THIS, not against `CONTEXT_TEMPLATE` directly — the raw template
/// carries the unexpanded `{module}` placeholder, so its `spec:` line never equals the one in a
/// real file. That mismatch is invisible while frontmatter is being stripped and appears the
/// moment stripping fails, which is exactly how a CRLF project came to be told every untouched
/// module had lessons.
///
/// This is not yet the single definition in the repository: `validator.rs` holds a hardcoded copy
/// of three of the four prompt bullets, and that copy has ALREADY drifted — it omits the Notes
/// bullet. Unifying it is outside this change's delivery scope.
pub(crate) fn generated_context_scaffold(module: &str) -> String {
    expand_companion_template(CONTEXT_TEMPLATE, module)
}

/// Spec filename from the module identity's final path component.
pub(crate) fn module_spec_filename(module: &str) -> String {
    let leaf = module.rsplit('/').next().unwrap_or(module);
    format!("{leaf}.spec.md")
}

fn expand_companion_template(template: &str, module: &str) -> String {
    template
        .replace("{module}.spec.md", &module_spec_filename(module))
        .replace("{module}", module)
}

fn module_yaml_name(module: &str) -> String {
    if module.starts_with('@') {
        serde_json::to_string(module).expect("module name is a JSON string")
    } else {
        module.to_string()
    }
}

const CONTEXT_TEMPLATE: &str = r#"---
spec: {module}.spec.md
---

## Key Decisions

- Record architectural or design decisions relevant to this spec.

## Files to Read First

- List the most important files an agent or new developer should read.

## Current Status

- Summarize implemented behavior, active work, and known blockers.

## Notes

- Capture useful links, investigation notes, and operational context.
"#;

const TESTING_TEMPLATE: &str = r#"---
spec: {module}.spec.md
---

## Automated Testing

List the automated tests and fixtures that protect this module.

| Test File | Type | What It Covers |
|-----------|------|----------------|

## Manual Testing

List manual QA flows, platform checks, and review notes for this module.

- [ ] Run the module's primary workflow and compare behavior against this spec.

## Edge Cases & Boundary Conditions

List boundary conditions, race risks, permission cases, and error paths.

| Scenario | Expected Behavior |
|----------|-------------------|
"#;

const DESIGN_TEMPLATE: &str = r#"---
spec: {module}.spec.md
sources: []
---

## Layout

- Document layout structure, responsive breakpoints, and positioning rules.

## Components

- Document component tree, inputs, outputs, and slots.

## Tokens

- Document color, spacing, typography, and state token overrides.

## Assets

- List icons, images, illustrations, and asset ownership.
"#;

const DEFAULT_TEMPLATE: &str = r#"---
module: module-name
version: 1
status: draft
files: []
db_tables: []
depends_on: []
---

# Module Name

## Purpose

Document this module's responsibility, inputs, outputs, and ownership boundaries.

## Public API

### Exported Functions

| Function | Parameters | Returns | Description |
|----------|-----------|---------|-------------|

### Exported Types

| Type | Description |
|------|-------------|

## Invariants

1. Define an invariant that must remain true for supported inputs.

## Behavioral Examples

### Scenario: Core behavior

- **Given** precondition
- **When** action
- **Then** result

## Error Cases

| Condition | Behavior |
|-----------|----------|

## Dependencies

### Consumes

| Module | What is used |
|--------|-------------|

### Consumed By

| Module | What is used |
|--------|-------------|

## Change Log

| Date | Author | Change |
|------|--------|--------|
"#;

/// Detect the primary language of a set of source files.
fn detect_primary_language(files: &[String]) -> Option<Language> {
    let mut counts = std::collections::HashMap::new();
    for file in files {
        let ext = Path::new(file)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");
        if let Some(lang) = Language::from_extension(ext) {
            *counts.entry(lang).or_insert(0usize) += 1;
        }
    }
    counts.into_iter().max_by_key(|(_, c)| *c).map(|(l, _)| l)
}

/// Get a language-specific spec template.
fn language_template(lang: Language) -> &'static str {
    match lang {
        Language::Swift => {
            r#"---
module: module-name
version: 1
status: draft
files: []
db_tables: []
depends_on: []
---

# Module Name

## Purpose

Document this module's responsibility, inputs, outputs, and ownership boundaries.

## Public API

### Types

| Type | Kind | Description |
|------|------|-------------|

### Protocols

| Protocol | Description |
|----------|-------------|

## Invariants

1. Define an invariant that must remain true for supported inputs.

## Behavioral Examples

### Scenario: Core behavior

- **Given** precondition
- **When** action
- **Then** result

## Error Cases

| Condition | Behavior |
|-----------|----------|

## Dependencies

### Consumes

| Module | What is used |
|--------|-------------|

### Consumed By

| Module | What is used |
|--------|-------------|

## Change Log

| Date | Author | Change |
|------|--------|--------|
"#
        }
        Language::Rust => {
            r#"---
module: module-name
version: 1
status: draft
files: []
db_tables: []
depends_on: []
---

# Module Name

## Purpose

Document this module's responsibility, inputs, outputs, and ownership boundaries.

## Public API

### Structs & Enums

| Type | Description |
|------|-------------|

### Traits

| Trait | Description |
|-------|-------------|

### Functions

| Function | Signature | Description |
|----------|-----------|-------------|

## Invariants

1. Define an invariant that must remain true for supported inputs.

## Behavioral Examples

### Scenario: Core behavior

- **Given** precondition
- **When** action
- **Then** result

## Error Cases

| Condition | Behavior |
|-----------|----------|

## Dependencies

### Consumes

| Crate/Module | What is used |
|-------------|-------------|

### Consumed By

| Module | What is used |
|--------|-------------|

## Change Log

| Date | Author | Change |
|------|--------|--------|
"#
        }
        Language::Kotlin | Language::Java => {
            r#"---
module: module-name
version: 1
status: draft
files: []
db_tables: []
depends_on: []
---

# Module Name

## Purpose

Document this module's responsibility, inputs, outputs, and ownership boundaries.

## Public API

### Classes & Interfaces

| Type | Kind | Description |
|------|------|-------------|

### Functions

| Function | Parameters | Returns | Description |
|----------|-----------|---------|-------------|

## Invariants

1. Define an invariant that must remain true for supported inputs.

## Behavioral Examples

### Scenario: Core behavior

- **Given** precondition
- **When** action
- **Then** result

## Error Cases

| Condition | Behavior |
|-----------|----------|

## Dependencies

### Consumes

| Module | What is used |
|--------|-------------|

### Consumed By

| Module | What is used |
|--------|-------------|

## Change Log

| Date | Author | Change |
|------|--------|--------|
"#
        }
        Language::Go => {
            r#"---
module: module-name
version: 1
status: draft
files: []
db_tables: []
depends_on: []
---

# Module Name

## Purpose

Document this package's responsibility, inputs, outputs, and ownership boundaries.

## Public API

### Types

| Type | Kind | Description |
|------|------|-------------|

### Functions

| Function | Signature | Description |
|----------|-----------|-------------|

## Invariants

1. Define an invariant that must remain true for supported inputs.

## Behavioral Examples

### Scenario: Core behavior

- **Given** precondition
- **When** action
- **Then** result

## Error Cases

| Condition | Behavior |
|-----------|----------|

## Dependencies

### Consumes

| Package | What is used |
|---------|-------------|

### Consumed By

| Package | What is used |
|---------|-------------|

## Change Log

| Date | Author | Change |
|------|--------|--------|
"#
        }
        Language::Python => {
            r#"---
module: module-name
version: 1
status: draft
files: []
db_tables: []
depends_on: []
---

# Module Name

## Purpose

Document this module's responsibility, inputs, outputs, and ownership boundaries.

## Public API

### Classes

| Class | Description |
|-------|-------------|

### Functions

| Function | Parameters | Returns | Description |
|----------|-----------|---------|-------------|

## Invariants

1. Define an invariant that must remain true for supported inputs.

## Behavioral Examples

### Scenario: Core behavior

- **Given** precondition
- **When** action
- **Then** result

## Error Cases

| Condition | Behavior |
|-----------|----------|

## Dependencies

### Consumes

| Module | What is used |
|--------|-------------|

### Consumed By

| Module | What is used |
|--------|-------------|

## Change Log

| Date | Author | Change |
|------|--------|--------|
"#
        }
        // TypeScript, C#, Dart, and fallback use the default template
        _ => DEFAULT_TEMPLATE,
    }
}

const EXPORT_TABLE_HEADER: &str = "| Export | Description |\n|--------|-------------|";

/// The description every row of a pre-populated export table carries until somebody writes one.
const EXPORT_ROW_PLACEHOLDER: &str =
    "Document the export's responsibility and caller-visible behavior.";

/// Whether `body` is still exactly what a built-in template puts under `## {section}`, or nothing
/// at all, so that no person's text is in it (#1198).
///
/// The export table `populate_public_api_table` fills in ahead of the template text is the
/// tool's own while every row still carries its placeholder description. Anything else, down to
/// one edited word, is somebody's text. Text from a project's own template is not recognized: a
/// project may mean its default wording to stay.
pub(crate) fn is_scaffold_section(section: &str, body: &str) -> bool {
    let body = body.replace("\r\n", "\n");
    let body = without_generated_export_table(body.trim());
    body.is_empty()
        || TEMPLATE_LANGUAGES
            .iter()
            .map(|language| language_template(*language))
            .any(|template| template_section(template, section) == Some(body))
}

/// One language for each built-in spec template; TypeScript stands for the default template.
const TEMPLATE_LANGUAGES: [Language; 6] = [
    Language::TypeScript,
    Language::Swift,
    Language::Rust,
    Language::Kotlin,
    Language::Go,
    Language::Python,
];

/// The trimmed text a template puts under `## {section}`.
fn template_section<'a>(template: &'a str, section: &str) -> Option<&'a str> {
    let heading = format!("\n## {section}\n");
    let (_, rest) = template.split_once(heading.as_str())?;
    Some(rest.split("\n## ").next().unwrap_or(rest).trim())
}

/// `body` without a leading export table whose every row is still generated.
fn without_generated_export_table(body: &str) -> &str {
    let Some(mut rest) = body
        .strip_prefix(EXPORT_TABLE_HEADER)
        .and_then(|rest| rest.strip_prefix('\n'))
    else {
        return body;
    };
    while rest.starts_with('|') {
        let (row, after) = rest.split_once('\n').unwrap_or((rest, ""));
        if !row.ends_with(&format!("` | {EXPORT_ROW_PLACEHOLDER} |")) {
            return body;
        }
        rest = after;
    }
    rest.trim()
}

// Creation commands enumerate metadata through retained directory handles. Exact
// files never cause a walk of their parent; every descendant directory is opened
// with no-follow semantics. Later export reads retain their existing root checks.
struct CreationSources<'a> {
    root: &'a Path,
    project: Dir,
    config: &'a SpecSyncConfig,
    remaining_entries: usize,
}

impl<'a> CreationSources<'a> {
    fn new(root: &'a Path, config: &'a SpecSyncConfig) -> Option<Self> {
        Some(Self {
            root,
            // not a project file read: a handle on the project root, beneath which every creation source is opened without following a link
            project: Dir::open_ambient_dir(root, cap_std::ambient_authority()).ok()?,
            config,
            remaining_entries: 100_000,
        })
    }

    fn normalized(selection: &str) -> Option<PathBuf> {
        if selection.contains('\\') {
            return None;
        }
        if !selection.is_empty()
            && Path::new(selection)
                .components()
                .all(|component| matches!(component, Component::CurDir))
        {
            return Some(PathBuf::new());
        }
        crate::validator::normalize_source_mapping(selection).map(PathBuf::from)
    }

    fn directory(&self, relative: &Path) -> io::Result<Dir> {
        let mut directory = self.project.try_clone()?;
        for component in relative.components() {
            let Component::Normal(name) = component else {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "unconfined source directory",
                ));
            };
            directory = Self::child_directory(&directory, name)?;
        }
        Ok(directory)
    }

    fn child_directory(parent: &Dir, name: &std::ffi::OsStr) -> io::Result<Dir> {
        let handle = parent.try_clone()?.into_std_file();
        // not a project file read: opens a directory handle without following a link at its name, beneath the retained project handle
        cap_primitives::fs::open_dir_nofollow(&handle, Path::new(name)).map(Dir::from_std_file)
    }

    fn excluded_directory(&self, relative: &Path) -> bool {
        relative.components().any(|component| {
            self.config
                .exclude_dirs
                .iter()
                .any(|excluded| component.as_os_str() == std::ffi::OsStr::new(excluded))
        })
    }

    fn eligible_file(&self, relative: &Path) -> bool {
        let path = self.root.join(relative);
        if self.excluded_directory(relative)
            || !has_configured_extension(
                &path,
                &self.config.source_extensions,
                self.config.include_extensionless,
            )
            || is_test_file(&path, self.root)
        {
            return false;
        }
        let relative = relative.to_string_lossy().replace('\\', "/");
        // Match the existing coverage exclusion policy; do not interpret these
        // configured strings as a different, more permissive glob language.
        !self.config.exclude_patterns.iter().any(|pattern| {
            if pattern.starts_with("**/") && pattern.ends_with("/**") {
                let part = pattern
                    .strip_prefix("**/")
                    .and_then(|value| value.strip_suffix("/**"))
                    .unwrap_or("");
                relative.contains(part)
            } else if let Some(suffix) = pattern.strip_prefix("**/") {
                if let Some(extension) = suffix.strip_prefix('*') {
                    relative.ends_with(extension)
                } else {
                    relative.ends_with(&format!("/{suffix}")) || relative == suffix
                }
            } else {
                relative.contains(pattern)
            }
        })
    }

    fn collect(&mut self, relative: &Path, recursive: bool) -> Option<Vec<PathBuf>> {
        if relative.components().count() > 256 {
            return None;
        }
        if self.excluded_directory(relative) {
            return Some(Vec::new());
        }
        let mut files = Vec::new();
        if relative.as_os_str().is_empty() {
            let directory = self.project.try_clone().ok()?;
            self.walk(&directory, relative, recursive, &mut files)?;
            return Some(files);
        }
        let parent = match self.directory(relative.parent()?) {
            Ok(parent) => parent,
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                ) =>
            {
                return Some(files);
            }
            Err(_) => return None,
        };
        let name = relative.file_name()?;
        let metadata = match parent.symlink_metadata(name) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Some(files),
            Err(_) => return None,
        };
        if creation_metadata_is_link(&metadata) {
            return None;
        }
        if metadata.is_file() {
            if self.eligible_file(relative) {
                files.push(relative.to_path_buf());
            }
        } else if metadata.is_dir() {
            let directory = Self::child_directory(&parent, name).ok()?;
            self.walk(&directory, relative, recursive, &mut files)?;
        }
        Some(files)
    }

    fn walk(
        &mut self,
        directory: &Dir,
        relative: &Path,
        recursive: bool,
        files: &mut Vec<PathBuf>,
    ) -> Option<()> {
        if relative.components().count() > 256 {
            return None;
        }
        for entry in directory.entries().ok()? {
            self.remaining_entries = self.remaining_entries.checked_sub(1)?;
            let name = entry.ok()?.file_name();
            let child = relative.join(&name);
            if child.components().count() > 256 {
                return None;
            }
            if self.excluded_directory(&child) {
                continue;
            }
            let metadata = directory.symlink_metadata(&name).ok()?;
            if creation_metadata_is_link(&metadata) {
                continue;
            }
            if metadata.is_file() && self.eligible_file(&child) {
                files.push(child);
            } else if metadata.is_dir() && recursive {
                let next = Self::child_directory(directory, &name).ok()?;
                self.walk(&next, &child, true, files)?;
            }
        }
        Some(())
    }
}

#[cfg(windows)]
fn creation_metadata_is_link(metadata: &cap_std::fs::Metadata) -> bool {
    use cap_std::fs::MetadataExt;
    metadata.file_attributes() & 0x0000_0400 != 0
}

#[cfg(not(windows))]
fn creation_metadata_is_link(metadata: &cap_std::fs::Metadata) -> bool {
    metadata.file_type().is_symlink()
}

/// Find configured non-test source files beneath a confined module directory.
/// Shared with validation's suggested expansion of directory mappings.
pub(crate) fn find_module_source_files(
    dir: &Path,
    config: &SpecSyncConfig,
    root: &Path,
) -> Vec<String> {
    let Some(mut sources) = CreationSources::new(root, config) else {
        return Vec::new();
    };
    let Ok(relative) = dir.strip_prefix(root) else {
        return Vec::new();
    };
    let relative = if relative.as_os_str().is_empty() {
        PathBuf::new()
    } else {
        let Some(relative) = relative.to_str().and_then(CreationSources::normalized) else {
            return Vec::new();
        };
        relative
    };
    let mut files: Vec<_> = sources
        .collect(&relative, true)
        .unwrap_or_default()
        .into_iter()
        .map(|path| root.join(path).to_string_lossy().replace('\\', "/"))
        .collect();
    files.sort();
    files.dedup();
    files
}

/// Find module sources with authoritative explicit mappings, then named
/// directories, then flat or exact selected files matching the module name.
pub fn find_files_for_module(
    root: &Path,
    module_name: &str,
    config: &SpecSyncConfig,
) -> Vec<String> {
    find_creation_module_sources(root, module_name, config, false)
}

fn find_creation_module_sources(
    root: &Path,
    module_name: &str,
    config: &SpecSyncConfig,
    combine_named_kinds: bool,
) -> Vec<String> {
    let Some(mut sources) = CreationSources::new(root, config) else {
        return Vec::new();
    };
    let mut files = Vec::new();
    let mut explicit_mapping = false;
    if let Some(module) = config.modules.get(module_name) {
        explicit_mapping = true;
        for selected in &module.files {
            let Some(relative) = CreationSources::normalized(selected) else {
                return Vec::new();
            };
            let Some(found) = sources.collect(&relative, true) else {
                return Vec::new();
            };
            files.extend(found);
        }
        // An explicit empty or missing mapping never falls through to guessing.
    } else {
        for selected in &config.source_dirs {
            let Some(base) = CreationSources::normalized(selected) else {
                return Vec::new();
            };
            let Some(found) = sources.collect(&base.join(module_name), true) else {
                return Vec::new();
            };
            files.extend(found);
        }
        if files.is_empty() || combine_named_kinds {
            for selected in &config.source_dirs {
                let Some(base) = CreationSources::normalized(selected) else {
                    return Vec::new();
                };
                let Some(found) = sources.collect(&base, false) else {
                    return Vec::new();
                };
                files.extend(found.into_iter().filter(|path| {
                    path.file_stem().and_then(|name| name.to_str()) == Some(module_name)
                }));
            }
        }
    }
    let mut files: Vec<_> = files
        .into_iter()
        .map(|path| root.join(path).to_string_lossy().replace('\\', "/"))
        .collect();
    files.sort();
    files.dedup();
    if explicit_mapping {
        // An explicit `config.modules` mapping is the author's own ownership
        // declaration and is honored as written.
        files
    } else {
        filter_unowned_candidates(root, config, files)
    }
}

/// Source selection for `new`, preserving its combined directory/flat matches
/// and using the same confined admission and unambiguous fallback as scaffold.
pub(crate) fn find_new_module_sources(
    root: &Path,
    module_name: &str,
    config: &SpecSyncConfig,
) -> Vec<String> {
    let mut files = find_creation_module_sources(root, module_name, config, true);
    if files.is_empty()
        && !config.modules.contains_key(module_name)
        && let Some(single) = find_single_source_fallback(root, config)
    {
        files.push(root.join(single).to_string_lossy().into_owned());
    }
    files
        .into_iter()
        .filter_map(|path| {
            Path::new(&path)
                .strip_prefix(root)
                .ok()
                .map(|relative| relative.to_string_lossy().replace('\\', "/"))
        })
        .collect()
}

/// Source files already claimed by an existing spec's frontmatter `files`
/// list, root-relative with forward slashes. Generation never claims these:
/// two specs mapping one source is the double-mapping defect (#611).
fn owned_source_files(root: &Path, config: &SpecSyncConfig) -> std::collections::HashSet<String> {
    let mut owned = std::collections::HashSet::new();
    for spec in crate::validator::find_spec_files(root, &root.join(&config.specs_dir)) {
        let Ok(content) =
            crate::util::read_project_string(root, &spec, crate::util::MAX_SPEC_FILE_BYTES)
        else {
            continue;
        };
        let Some(parsed) = crate::parser::parse_frontmatter(&content.replace("\r\n", "\n")) else {
            continue;
        };
        for file in &parsed.frontmatter.files {
            if let Some(normalized) = crate::validator::normalize_source_mapping(file) {
                owned.insert(normalized);
            }
        }
    }
    owned
}

/// Keep only root-joined candidate paths no existing spec claims. Explicit
/// `config.modules` mappings are the author's own declaration and never pass
/// through this filter.
fn filter_unowned_candidates(
    root: &Path,
    config: &SpecSyncConfig,
    candidates: Vec<String>,
) -> Vec<String> {
    if candidates.is_empty() {
        return candidates;
    }
    let owned = owned_source_files(root, config);
    if owned.is_empty() {
        return candidates;
    }
    candidates
        .into_iter()
        .filter(|candidate| {
            // Candidates are root-joined by construction; one that fails to
            // strip is not a project file the ownership set could name.
            let Ok(relative) = Path::new(candidate).strip_prefix(root) else {
                return true;
            };
            !owned.contains(&relative.to_string_lossy().replace('\\', "/"))
        })
        .collect()
}

/// The project's only distinct eligible file across exact and directory source
/// selections, or None when no file, ambiguity or inconclusive traversal exists.
pub fn find_single_source_fallback(root: &Path, config: &SpecSyncConfig) -> Option<String> {
    let mut sources = CreationSources::new(root, config)?;
    let mut files = std::collections::BTreeSet::new();
    for selected in &config.source_dirs {
        let relative = CreationSources::normalized(selected)?;
        files.extend(sources.collect(&relative, true)?);
        if files.len() > 1 {
            return None;
        }
    }
    let candidate = files
        .into_iter()
        .next()
        .map(|path| path.to_string_lossy().replace('\\', "/"))?;
    // The one eligible file may already belong to an existing spec; the
    // fallback must not claim it for a second owner (#611).
    let owned = owned_source_files(root, config);
    if owned.contains(&candidate) {
        return None;
    }
    Some(candidate)
}

/// Generate a spec from a template, using language-aware defaults.
///
/// `config` supplies the export surface (`export_level`, `parse_mode`) the
/// pre-populated Public API table is drawn from, so a scaffolded spec documents
/// exactly what `check`/`score` will grade it against (#474).
pub fn generate_spec(
    module_name: &str,
    source_files: &[String],
    root: &Path,
    specs_dir: &Path,
    config: &SpecSyncConfig,
) -> String {
    let template_path = specs_dir.join("_template.spec.md");
    let template = if template_path.exists() {
        // User-provided template takes priority
        crate::util::read_project_string(root, &template_path, crate::util::MAX_SPEC_FILE_BYTES)
            .unwrap_or_else(|_| DEFAULT_TEMPLATE.to_string())
    } else {
        // Use language-specific template
        match detect_primary_language(source_files) {
            Some(lang) => language_template(lang).to_string(),
            None => DEFAULT_TEMPLATE.to_string(),
        }
    };

    render_spec_template(module_name, source_files, root, template, config)
}

fn render_spec_template(
    module_name: &str,
    source_files: &[String],
    root: &Path,
    template: String,
    config: &SpecSyncConfig,
) -> String {
    let title = module_name
        .split('-')
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(c) => c.to_uppercase().to_string() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ");

    // Make paths relative to root
    let files_yaml: String = source_files
        .iter()
        .map(|f| {
            let rel = Path::new(f)
                .strip_prefix(root.to_string_lossy().as_ref())
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|_| f.clone());
            format!("  - {rel}")
        })
        .collect::<Vec<_>>()
        .join("\n");

    let mut spec = template;

    // Replace module name
    let module_re = regex::Regex::new(r"(?m)^module:\s*.+$").unwrap();
    spec = module_re
        .replace(&spec, format!("module: {}", module_yaml_name(module_name)))
        .to_string();

    // Replace status
    let status_re = regex::Regex::new(r"(?m)^status:\s*.+$").unwrap();
    spec = status_re.replace(&spec, "status: draft").to_string();

    // Replace version
    let version_re = regex::Regex::new(r"(?m)^version:\s*.+$").unwrap();
    spec = version_re.replace(&spec, "version: 1").to_string();

    // Replace files list (handles both `files: []` and multi-line YAML list).
    // With no detected source files emit `files: []` — a bare `files:` parses
    // as YAML null and fails the tool's own frontmatter validation.
    let files_re = regex::Regex::new(r"(?m)^files:\s*\[\]|^files:\n(?:\s+-\s+.+\n?)*").unwrap();
    if source_files.is_empty() {
        spec = files_re.replace(&spec, "files: []\n").to_string();
    } else {
        spec = files_re
            .replace(&spec, format!("files:\n{files_yaml}\n"))
            .to_string();
    }

    // Replace title
    let title_re = regex::Regex::new(r"(?m)^# .+$").unwrap();
    spec = title_re.replace(&spec, format!("# {title}")).to_string();

    // Clear db_tables
    let db_re = regex::Regex::new(r"(?m)^db_tables:\n(?:\s+-\s+.+\n?)*").unwrap();
    spec = db_re.replace(&spec, "db_tables: []\n").to_string();

    // Pre-populate the Public API table from detected exports so generated
    // specs document their API surface like `specsync new` does.
    let exports = collect_exports_for_files(root, source_files, config);
    spec = populate_public_api_table(&spec, &exports);

    spec
}

/// Collect deduplicated exported symbols across a module's source files.
///
/// Paths may be absolute or root-relative; anything escaping the project root
/// is skipped (consistency with validate/score/diff).
///
/// Extraction follows the project's configured `export_level` and `parse_mode`.
/// Hard-coding member/regex here scaffolded rows for symbols the configured
/// contract excludes, which `check` then rejected as "Spec documents 'x' but no
/// matching export found in source" (#474).
pub fn collect_exports_for_files(
    root: &Path,
    source_files: &[String],
    config: &SpecSyncConfig,
) -> Vec<String> {
    let mut all_exports: Vec<String> = Vec::new();
    for file in source_files {
        let rel = Path::new(file)
            .strip_prefix(root)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| file.clone());
        if !crate::validator::source_within_root(root, &rel) {
            continue;
        }
        let full_path = root.join(&rel);
        all_exports.extend(crate::exports::get_exported_symbols_full(
            root,
            &full_path,
            config.export_level,
            config.parse_mode,
        ));
    }
    let mut seen = std::collections::HashSet::new();
    all_exports.retain(|s| seen.insert(s.clone()));
    all_exports
}

/// Insert a populated export table directly under the `## Public API` heading.
/// Leaves the spec untouched when no exports were detected.
pub fn populate_public_api_table(spec: &str, exports: &[String]) -> String {
    if exports.is_empty() {
        return spec.to_string();
    }
    let rows: String = exports
        .iter()
        .map(|e| format!("| `{e}` | {EXPORT_ROW_PLACEHOLDER} |"))
        .collect::<Vec<_>>()
        .join("\n");
    let heading_re = regex::Regex::new(r"(?m)^## Public API[ \t]*$").unwrap();
    let replacement = format!("## Public API\n\n{EXPORT_TABLE_HEADER}\n{rows}\n");
    heading_re
        .replace(spec, regex::NoExpand(&replacement))
        .to_string()
}

/// Generate deterministic spec content for a module from the built-in template.
fn generate_module_spec(
    module_name: &str,
    module_files: &[String],
    root: &Path,
    specs_dir: &Path,
    config: &SpecSyncConfig,
) -> String {
    generate_spec(module_name, module_files, root, specs_dir, config)
}

/// Create a new spec file. `new`, `scaffold`, `add-spec`, the wizard and `import` all write
/// theirs here, through `create_project_file`: the spec path, or its directory, can be committed
/// as a symbolic link, and a check with `exists()` passes a dangling one (REQ-generator-010).
/// A file already at the path is an error, since each caller has looked for one first.
pub fn create_spec_file(root: &Path, spec_file: &Path, content: &str) -> std::io::Result<()> {
    if crate::util::create_project_file(root, spec_file, content.as_bytes())? {
        Ok(())
    } else {
        Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "a spec file is already there",
        ))
    }
}

/// Create one companion file and say so. An existing file is left as it is. The file is created
/// through `create_project_file`, so a path that is a dangling link, or leaves the project
/// through a link, is refused on stderr and the other companions go on (REQ-generator-010).
fn write_new_companion(root: &Path, path: &Path, name: &str, content: &str) {
    match crate::util::create_project_file(root, path, content.as_bytes()) {
        Ok(true) => println!("    {} Generated {name}", "✓".green()),
        Ok(false) => {}
        Err(error) => eprintln!("    {} Skipped {name}: {error}", "error:".red().bold()),
    }
}

/// Generate companion files (tasks.md, context.md, requirements.md, testing.md,
/// and optionally design.md) alongside a spec file.
fn generate_companion_files(root: &Path, spec_dir: &Path, module_name: &str, design_enabled: bool) {
    let tasks_path = spec_dir.join("tasks.md");
    let context_path = spec_dir.join("context.md");
    let requirements_path = spec_dir.join("requirements.md");
    let testing_path = spec_dir.join("testing.md");

    if !tasks_path.exists() {
        let content = expand_companion_template(TASKS_TEMPLATE, module_name);
        write_new_companion(root, &tasks_path, "tasks.md", &content);
    }

    if !context_path.exists() {
        let content = expand_companion_template(CONTEXT_TEMPLATE, module_name);
        write_new_companion(root, &context_path, "context.md", &content);
    }

    if !requirements_path.exists() {
        let content = expand_companion_template(REQUIREMENTS_TEMPLATE, module_name);
        write_new_companion(root, &requirements_path, "requirements.md", &content);
    }

    if !testing_path.exists() {
        let content = expand_companion_template(TESTING_TEMPLATE, module_name);
        write_new_companion(root, &testing_path, "testing.md", &content);
    }

    if design_enabled {
        let design_path = spec_dir.join("design.md");
        if !design_path.exists() {
            let content = expand_companion_template(DESIGN_TEMPLATE, module_name);
            write_new_companion(root, &design_path, "design.md", &content);
        }
    }
}

/// Generate companion files for a given spec.
///
/// When `design_enabled` is true, a `design.md` companion is also generated.
pub fn generate_companion_files_for_spec(
    root: &Path,
    spec_dir: &Path,
    module_name: &str,
    design_enabled: bool,
) {
    generate_companion_files(root, spec_dir, module_name, design_enabled);
}

/// The template files `scaffold --template` reads from the directory the person names.
const TEMPLATE_FILES: &[&str] = &[
    "spec.md",
    "tasks.md",
    "context.md",
    "requirements.md",
    "testing.md",
    "design.md",
];

/// A template in the directory the person names with `--template`, read without blocking and
/// within the spec bound (REQ-cmd-scaffold-009, REQ-util-011).
fn read_template(path: &Path) -> io::Result<String> {
    let bytes = crate::util::read_typed_file(path, crate::util::MAX_SPEC_FILE_BYTES)?;
    String::from_utf8(bytes).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{} is not valid UTF-8", path.display()),
        )
    })
}

/// Check every template file `scaffold --template` would read before anything is written: a
/// FIFO, a device or a file over the bound is refused with the path and the reason
/// (REQ-cmd-scaffold-009).
pub fn check_template_dir(template_dir: &Path) -> Result<(), String> {
    for name in TEMPLATE_FILES {
        let path = template_dir.join(name);
        if !path.exists() {
            continue;
        }
        read_template(&path)
            .map_err(|error| format!("cannot use template {}: {error}", path.display()))?;
    }
    Ok(())
}

/// Generate a spec using templates from a custom template directory.
/// Looks for `spec.md`, `tasks.md`, `context.md`, `requirements.md`, `testing.md` in the template dir.
/// Falls back to built-in templates for any missing template files.
pub fn generate_spec_from_custom_template(
    template_dir: &Path,
    module_name: &str,
    source_files: &[String],
    root: &Path,
    config: &SpecSyncConfig,
) -> String {
    let template_file = template_dir.join("spec.md");
    let template = if template_file.exists() {
        read_template(&template_file).unwrap_or_else(|_| DEFAULT_TEMPLATE.to_string())
    } else {
        // No custom spec template — use language-aware default
        match detect_primary_language(source_files) {
            Some(lang) => language_template(lang).to_string(),
            None => DEFAULT_TEMPLATE.to_string(),
        }
    };

    let title = module_name
        .split('-')
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(c) => c.to_uppercase().to_string() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ");

    let files_yaml: String = source_files
        .iter()
        .map(|f| {
            let rel = Path::new(f)
                .strip_prefix(root.to_string_lossy().as_ref())
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|_| f.clone());
            format!("  - {rel}")
        })
        .collect::<Vec<_>>()
        .join("\n");

    let mut spec = template;

    let module_re = regex::Regex::new(r"(?m)^module:\s*.+$").unwrap();
    spec = module_re
        .replace(&spec, format!("module: {}", module_yaml_name(module_name)))
        .to_string();

    let status_re = regex::Regex::new(r"(?m)^status:\s*.+$").unwrap();
    spec = status_re.replace(&spec, "status: draft").to_string();

    let version_re = regex::Regex::new(r"(?m)^version:\s*.+$").unwrap();
    spec = version_re.replace(&spec, "version: 1").to_string();

    let files_re = regex::Regex::new(r"(?m)^files:\s*\[\]|^files:\n(?:\s+-\s+.+\n?)*").unwrap();
    if source_files.is_empty() {
        spec = files_re.replace(&spec, "files: []\n").to_string();
    } else {
        spec = files_re
            .replace(&spec, format!("files:\n{files_yaml}\n"))
            .to_string();
    }

    let title_re = regex::Regex::new(r"(?m)^# .+$").unwrap();
    spec = title_re.replace(&spec, format!("# {title}")).to_string();

    let db_re = regex::Regex::new(r"(?m)^db_tables:\n(?:\s+-\s+.+\n?)*").unwrap();
    spec = db_re.replace(&spec, "db_tables: []\n").to_string();

    let exports = collect_exports_for_files(root, source_files, config);
    populate_public_api_table(&spec, &exports)
}

/// Generate companion files from a custom template directory.
/// Falls back to built-in templates for any missing files.
pub fn generate_companion_files_from_template(
    root: &Path,
    spec_dir: &Path,
    module_name: &str,
    template_dir: &Path,
    design_enabled: bool,
) {
    let tasks_path = spec_dir.join("tasks.md");
    let context_path = spec_dir.join("context.md");
    let requirements_path = spec_dir.join("requirements.md");
    let testing_path = spec_dir.join("testing.md");

    if !tasks_path.exists() {
        let template_file = template_dir.join("tasks.md");
        let content = if template_file.exists() {
            read_template(&template_file)
                .unwrap_or_else(|_| TASKS_TEMPLATE.to_string())
                .replace("{module}.spec.md", &module_spec_filename(module_name))
                .replace("{module}", module_name)
        } else {
            expand_companion_template(TASKS_TEMPLATE, module_name)
        };
        write_new_companion(root, &tasks_path, "tasks.md", &content);
    }

    if !context_path.exists() {
        let template_file = template_dir.join("context.md");
        let content = if template_file.exists() {
            read_template(&template_file)
                .unwrap_or_else(|_| CONTEXT_TEMPLATE.to_string())
                .replace("{module}.spec.md", &module_spec_filename(module_name))
                .replace("{module}", module_name)
        } else {
            expand_companion_template(CONTEXT_TEMPLATE, module_name)
        };
        write_new_companion(root, &context_path, "context.md", &content);
    }

    if !requirements_path.exists() {
        let template_file = template_dir.join("requirements.md");
        let content = if template_file.exists() {
            read_template(&template_file)
                .unwrap_or_else(|_| REQUIREMENTS_TEMPLATE.to_string())
                .replace("{module}.spec.md", &module_spec_filename(module_name))
                .replace("{module}", module_name)
        } else {
            expand_companion_template(REQUIREMENTS_TEMPLATE, module_name)
        };
        write_new_companion(root, &requirements_path, "requirements.md", &content);
    }

    if !testing_path.exists() {
        let template_file = template_dir.join("testing.md");
        let content = if template_file.exists() {
            read_template(&template_file)
                .unwrap_or_else(|_| TESTING_TEMPLATE.to_string())
                .replace("{module}.spec.md", &module_spec_filename(module_name))
                .replace("{module}", module_name)
        } else {
            expand_companion_template(TESTING_TEMPLATE, module_name)
        };
        write_new_companion(root, &testing_path, "testing.md", &content);
    }

    if design_enabled {
        let design_path = spec_dir.join("design.md");
        if !design_path.exists() {
            let template_file = template_dir.join("design.md");
            let content = if template_file.exists() {
                read_template(&template_file)
                    .unwrap_or_else(|_| DESIGN_TEMPLATE.to_string())
                    .replace("{module}.spec.md", &module_spec_filename(module_name))
                    .replace("{module}", module_name)
            } else {
                expand_companion_template(DESIGN_TEMPLATE, module_name)
            };
            write_new_companion(root, &design_path, "design.md", &content);
        }
    }
}

/// Outcome of a spec-generation run.
#[derive(Debug, Default)]
pub struct GenerationOutcome {
    /// Number of spec files written.
    pub generated: usize,
    /// Paths (relative to root) of the spec files written.
    pub generated_paths: Vec<String>,
    /// Unspecced modules skipped because no source files were found.
    pub skipped_no_files: Vec<String>,
}

/// Generate CLI scaffolds through a retained project-root capability.
///
/// This is intentionally separate from the ambient-path API used by MCP's
/// snapshot-and-publication transaction. Every project filesystem side effect
/// in this path is relative to `project`, so replacing the requested public
/// root cannot redirect a write into the replacement.
pub(crate) fn generate_specs_for_unspecced_modules_retained(
    project: &Dir,
    root: &Path,
    report: &CoverageReport,
    config: &SpecSyncConfig,
    progress: bool,
) -> Result<GenerationOutcome, String> {
    let specs_relative = confined_generation_path(Path::new(&config.specs_dir), "specs directory")?;
    let mut outcome = GenerationOutcome::default();
    let module_bindings = module_file_bindings_from_coverage(report, config);

    for module_name in &report.unspecced_modules {
        let module_relative =
            confined_generation_path(&specs_relative.join(module_name), "module destination")?;
        let spec_relative = module_relative.join(module_spec_filename(module_name));
        if project.try_exists(&spec_relative).map_err(|error| {
            format!(
                "Cannot inspect retained generate destination {}: {error}",
                spec_relative.display()
            )
        })? {
            let metadata = project.symlink_metadata(&spec_relative).map_err(|error| {
                format!(
                    "Cannot inspect retained generate destination {}: {error}",
                    spec_relative.display()
                )
            })?;
            if !metadata.is_file() || metadata.is_symlink() {
                return Err(format!(
                    "Generate destination {} must be a regular non-link file",
                    spec_relative.display()
                ));
            }
            continue;
        }

        let module_files = module_bindings
            .get(module_name)
            .cloned()
            .unwrap_or_default();
        if module_files.is_empty() {
            outcome.skipped_no_files.push(module_name.clone());
            continue;
        }

        // checked project write: through the retained project directory handle, which cannot leave the project
        project.create_dir_all(&module_relative).map_err(|error| {
            format!(
                "Cannot create retained generate directory {}: {error}",
                module_relative.display()
            )
        })?;

        let template = retained_generation_template(root, project, &specs_relative, &module_files);
        let spec_content = render_spec_template(module_name, &module_files, root, template, config);
        match write_new_retained_file(project, &spec_relative, spec_content.as_bytes()) {
            Ok(true) => {
                if progress {
                    println!(
                        "  {} Generated {} ({} files)",
                        "✓".green(),
                        spec_relative.display(),
                        module_files.len()
                    );
                }
                generate_retained_companion_files(
                    project,
                    &module_relative,
                    module_name,
                    config.companions.design,
                    progress,
                );
                if progress {
                    let _ = std::io::stdout().flush();
                }
                outcome.generated += 1;
                outcome
                    .generated_paths
                    .push(spec_relative.to_string_lossy().replace('\\', "/"));
            }
            Ok(false) => {}
            Err(error) => {
                return Err(format!(
                    "Cannot write retained generated spec {}: {error}",
                    spec_relative.display()
                ));
            }
        }
    }

    Ok(outcome)
}

pub(crate) fn confined_generation_path(path: &Path, label: &str) -> Result<PathBuf, String> {
    if path.is_absolute() {
        return Err(format!(
            "Generate {label} must remain beneath the retained project root: {}",
            path.display()
        ));
    }
    let mut relative = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::Normal(name) => relative.push(name),
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(format!(
                    "Generate {label} must remain beneath the retained project root: {}",
                    path.display()
                ));
            }
        }
    }
    Ok(relative)
}

fn module_file_bindings_from_coverage(
    report: &CoverageReport,
    config: &SpecSyncConfig,
) -> std::collections::HashMap<String, Vec<String>> {
    let selected: std::collections::HashSet<&str> = report
        .unspecced_modules
        .iter()
        .map(String::as_str)
        .collect();
    let mut manifest_roots: std::collections::HashMap<PathBuf, Vec<&str>> =
        std::collections::HashMap::new();
    for (name, paths) in &report.manifest_module_paths {
        // An explicit mapping is authoritative, including when it matches no files.
        if config.modules.contains_key(name) {
            continue;
        }
        for path in paths {
            if let Some(path) = crate::validator::normalize_source_mapping(path) {
                manifest_roots
                    .entry(PathBuf::from(path))
                    .or_default()
                    .push(name);
            }
        }
    }
    for names in manifest_roots.values_mut() {
        // Shared roots and targets get one owner, independent of discovery order.
        // Batch selection wins ties, but cannot take an unselected exact target.
        names.sort_by_key(|name| (!selected.contains(name), *name));
        names.dedup();
    }
    let mut manifest_owners = std::collections::HashMap::new();
    for source in &report.unspecced_files {
        let source_path = Path::new(source);
        // Exact targets precede their nearest enclosing root, then broader roots.
        let owner = source_path.ancestors().find_map(|root| {
            manifest_roots.get(root)?.iter().copied().find(|name| {
                // A manifest directory whose spec already exists must not
                // block named scaffolds for its remaining uncovered files.
                (source_path == root || selected.contains(name))
                    && !has_more_specific_module_binding(source_path, root, name, config)
            })
        });
        if let Some(owner) = owner {
            manifest_owners.insert(source.as_str(), owner);
        }
    }

    let mut bindings = std::collections::HashMap::new();
    for module_name in &report.unspecced_modules {
        let mut files = named_module_files_from_coverage(report, module_name, config);
        if !config.modules.contains_key(module_name) {
            files.retain(|source| {
                manifest_owners
                    .get(source.as_str())
                    .is_none_or(|owner| *owner == module_name)
            });
            files.extend(
                report
                    .unspecced_files
                    .iter()
                    .filter(|source| {
                        manifest_owners
                            .get(source.as_str())
                            .is_some_and(|owner| *owner == module_name)
                    })
                    .cloned(),
            );
        }
        files.sort();
        files.dedup();
        bindings.insert(module_name.clone(), files);
    }
    bindings
}

#[cfg(test)]
fn module_files_from_coverage(
    report: &CoverageReport,
    module_name: &str,
    config: &SpecSyncConfig,
) -> Vec<String> {
    module_file_bindings_from_coverage(report, config)
        .remove(module_name)
        .unwrap_or_default()
}

fn has_more_specific_module_binding(
    source: &Path,
    manifest_root: &Path,
    module_name: &str,
    config: &SpecSyncConfig,
) -> bool {
    for (name, module) in &config.modules {
        if name != module_name
            && module.files.iter().any(|path| {
                crate::validator::normalize_source_mapping(path)
                    .is_some_and(|path| source.starts_with(path))
            })
        {
            return true;
        }
    }
    // An exact manifest target is more specific than a guessed file stem.
    if source == manifest_root {
        return false;
    }
    for root in &config.source_dirs {
        let root = if root == "." {
            PathBuf::new()
        } else {
            let Some(root) = crate::validator::normalize_source_mapping(root) else {
                continue;
            };
            PathBuf::from(root)
        };
        let Ok(relative) = source.strip_prefix(&root) else {
            continue;
        };
        if relative.components().count() > 1 {
            let Some(Component::Normal(name)) = relative.components().next() else {
                continue;
            };
            let directory = root.join(name);
            if name != module_name
                && directory != manifest_root
                && directory.starts_with(manifest_root)
            {
                return true;
            }
        } else if let Some(stem) = source.file_stem().and_then(|stem| stem.to_str())
            && stem != module_name
            && !matches!(stem, "main" | "lib" | "mod" | "index" | "__init__" | "app")
        {
            return true;
        }
    }
    false
}

fn named_module_files_from_coverage(
    report: &CoverageReport,
    module_name: &str,
    config: &SpecSyncConfig,
) -> Vec<String> {
    let mut module_files = Vec::new();
    let uncovered_files: std::collections::HashSet<&str> =
        report.unspecced_files.iter().map(String::as_str).collect();

    if let Some(module) = config.modules.get(module_name) {
        for configured in &module.files {
            let Some(configured) = crate::validator::normalize_source_mapping(configured) else {
                continue;
            };
            let configured = Path::new(&configured);
            module_files.extend(
                report
                    .unspecced_files
                    .iter()
                    .filter(|source| {
                        let source = Path::new(source);
                        source == configured || source.starts_with(configured)
                    })
                    .cloned(),
            );
        }
        module_files.sort();
        module_files.dedup();
        return module_files;
    }

    for source_dir in &config.source_dirs {
        let source_dir = if source_dir == "." {
            PathBuf::new()
        } else {
            let Some(source_dir) = crate::validator::normalize_source_mapping(source_dir) else {
                continue;
            };
            PathBuf::from(source_dir)
        };
        let module_dir = source_dir.join(module_name);
        // A workspace source container such as crates/demo/src belongs to its
        // manifest package, rather than to a guessed module named "src".
        if report.manifest_module_paths.iter().any(|(name, paths)| {
            name != module_name
                && report.unspecced_modules.contains(name)
                && paths.iter().any(|path| {
                    crate::validator::normalize_source_mapping(path).is_some_and(|path| {
                        !uncovered_files.contains(path.as_str())
                            && Path::new(&path).starts_with(&module_dir)
                    })
                })
        }) {
            continue;
        }
        module_files.extend(
            report
                .unspecced_files
                .iter()
                .filter(|source| Path::new(source).starts_with(&module_dir))
                .cloned(),
        );
    }

    if module_files.is_empty() {
        for source_dir in &config.source_dirs {
            let source_dir = if source_dir == "." {
                PathBuf::new()
            } else {
                let Some(source_dir) = crate::validator::normalize_source_mapping(source_dir)
                else {
                    continue;
                };
                PathBuf::from(source_dir)
            };
            module_files.extend(
                report
                    .unspecced_files
                    .iter()
                    .filter(|source| {
                        let source = Path::new(source);
                        source.parent().unwrap_or_else(|| Path::new("")) == source_dir
                            && source.file_stem().and_then(|stem| stem.to_str())
                                == Some(module_name)
                    })
                    .cloned(),
            );
        }
    }

    module_files.sort();
    module_files.dedup();
    module_files
}

fn retained_generation_template(
    root: &Path,
    project: &Dir,
    specs_relative: &Path,
    source_files: &[String],
) -> String {
    let _ = project;
    crate::util::read_project_string(
        root,
        &root.join(specs_relative).join("_template.spec.md"),
        crate::util::MAX_SPEC_FILE_BYTES,
    )
    .unwrap_or_else(|_| match detect_primary_language(source_files) {
        Some(language) => language_template(language).to_string(),
        None => DEFAULT_TEMPLATE.to_string(),
    })
}

fn write_new_retained_file(project: &Dir, relative: &Path, content: &[u8]) -> io::Result<bool> {
    let mut options = OpenOptions::new();
    // checked project write: an exclusive create through the retained project directory handle
    options.write(true).create_new(true);
    // checked project write: the exclusive create set up just above, through the retained project directory handle
    // not a project file read: the same open, for writing only
    let mut file = match project.open_with(relative, &options) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => return Ok(false),
        Err(error) => return Err(error),
    };
    file.write_all(content)?;
    file.flush()?;
    Ok(true)
}

fn generate_retained_companion_files(
    project: &Dir,
    module_relative: &Path,
    module_name: &str,
    design_enabled: bool,
    progress: bool,
) {
    let companions = [
        ("tasks.md", TASKS_TEMPLATE),
        ("context.md", CONTEXT_TEMPLATE),
        ("requirements.md", REQUIREMENTS_TEMPLATE),
        ("testing.md", TESTING_TEMPLATE),
    ];
    for (name, template) in companions {
        let content = expand_companion_template(template, module_name);
        if write_new_retained_file(project, &module_relative.join(name), content.as_bytes())
            .is_ok_and(|created| created)
            && progress
        {
            println!("    {} Generated {name}", "✓".green());
        }
    }
    if design_enabled {
        let content = expand_companion_template(DESIGN_TEMPLATE, module_name);
        if write_new_retained_file(
            project,
            &module_relative.join("design.md"),
            content.as_bytes(),
        )
        .is_ok_and(|created| created)
            && progress
        {
            println!("    {} Generated design.md", "✓".green());
        }
    }
}

/// Generate spec files for all unspecced modules.
/// Returns the deterministic generation outcome.
#[allow(dead_code)]
pub fn generate_specs_for_unspecced_modules(
    root: &Path,
    report: &CoverageReport,
    config: &SpecSyncConfig,
) -> GenerationOutcome {
    let specs_dir = root.join(&config.specs_dir);
    let mut outcome = GenerationOutcome::default();
    let module_bindings = module_file_bindings_from_coverage(report, config);

    for module_name in &report.unspecced_modules {
        let spec_dir = specs_dir.join(module_name);
        let spec_file = spec_dir.join(module_spec_filename(module_name));

        if spec_file.exists() {
            continue;
        }

        let module_files = module_bindings
            .get(module_name)
            .cloned()
            .unwrap_or_default();

        if module_files.is_empty() {
            outcome.skipped_no_files.push(module_name.clone());
            continue;
        }

        if let Err(e) = crate::util::create_project_dir(root, &spec_dir) {
            eprintln!("  Failed to create {}: {e}", spec_dir.display());
            continue;
        }

        let spec_content =
            generate_module_spec(module_name, &module_files, root, &specs_dir, config);

        // An exclusive, confined create: a dangling or outward link at the spec is refused.
        match crate::util::create_project_file(root, &spec_file, spec_content.as_bytes()) {
            Ok(true) => {
                let rel = spec_file.strip_prefix(root).unwrap_or(&spec_file);
                println!(
                    "  {} Generated {} ({} files)",
                    "✓".green(),
                    rel.display(),
                    module_files.len()
                );
                generate_companion_files(root, &spec_dir, module_name, config.companions.design);
                let _ = std::io::stdout().flush();
                outcome.generated += 1;
                outcome
                    .generated_paths
                    .push(rel.to_string_lossy().to_string());
            }
            // The spec appeared since the look above: it is kept.
            Ok(false) => {}
            Err(e) => {
                eprintln!("  Failed to write {}: {e}", spec_file.display());
            }
        }
    }

    outcome
}

/// Generate spec files for all unspecced modules without per-file progress
/// output (used by JSON and MCP callers). Returns the generation outcome,
/// including the paths of the spec files written.
pub fn generate_specs_for_unspecced_modules_paths(
    root: &Path,
    report: &CoverageReport,
    config: &SpecSyncConfig,
) -> GenerationOutcome {
    let specs_dir = root.join(&config.specs_dir);
    let mut outcome = GenerationOutcome::default();
    let module_bindings = module_file_bindings_from_coverage(report, config);

    for module_name in &report.unspecced_modules {
        let spec_dir = specs_dir.join(module_name);
        let spec_file = spec_dir.join(module_spec_filename(module_name));

        if spec_file.exists() {
            continue;
        }

        let module_files = module_bindings
            .get(module_name)
            .cloned()
            .unwrap_or_default();

        if module_files.is_empty() {
            outcome.skipped_no_files.push(module_name.clone());
            continue;
        }

        if crate::util::create_project_dir(root, &spec_dir).is_err() {
            continue;
        }

        let spec_content =
            generate_module_spec(module_name, &module_files, root, &specs_dir, config);

        if crate::util::create_project_file(root, &spec_file, spec_content.as_bytes())
            .is_ok_and(|created| created)
        {
            let rel = spec_file
                .strip_prefix(root)
                .unwrap_or(&spec_file)
                .to_string_lossy()
                .to_string();
            outcome.generated += 1;
            outcome.generated_paths.push(rel);
        }
    }

    outcome
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn creation_source_selection_accepts_exact_files_and_name_matches() {
        let temp = TempDir::new().unwrap();
        let root = temp.path();
        fs::write(root.join("lib.rs"), "pub fn library() {}\n").unwrap();
        fs::write(root.join("main.rs"), "pub fn executable() {}\n").unwrap();
        let mut config = SpecSyncConfig {
            source_dirs: vec!["lib.rs".into(), "src".into()],
            ..SpecSyncConfig::default()
        };
        assert_eq!(
            find_single_source_fallback(root, &config).as_deref(),
            Some("lib.rs")
        );
        assert_eq!(
            find_files_for_module(root, "lib", &config),
            vec![root.join("lib.rs").to_string_lossy()]
        );
        config.source_dirs.push("main.rs".into());
        assert_eq!(find_single_source_fallback(root, &config), None);
        assert_eq!(
            find_files_for_module(root, "main", &config),
            vec![root.join("main.rs").to_string_lossy()]
        );
    }

    #[test]
    fn creation_source_selection_deduplicates_file_directory_overlap() {
        let temp = TempDir::new().unwrap();
        let root = temp.path();
        fs::create_dir(root.join("src")).unwrap();
        fs::write(root.join("src/lib.rs"), "pub fn library() {}\n").unwrap();
        let config = SpecSyncConfig {
            source_dirs: vec![
                "src/lib.rs".into(),
                "src".into(),
                "./src".into(),
                "./src/lib.rs".into(),
            ],
            ..SpecSyncConfig::default()
        };
        assert_eq!(
            find_single_source_fallback(root, &config).as_deref(),
            Some("src/lib.rs")
        );
        assert_eq!(
            find_files_for_module(root, "lib", &config),
            vec![root.join("src/lib.rs").to_string_lossy()]
        );
    }

    #[test]
    fn creation_source_selection_keeps_directory_priorities_and_explicit_dot() {
        let temp = TempDir::new().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("src/widget")).unwrap();
        fs::write(root.join("src/widget/index.rs"), "pub fn nested() {}\n").unwrap();
        fs::write(root.join("src/widget.rs"), "pub fn flat() {}\n").unwrap();
        let config = SpecSyncConfig::default();
        assert_eq!(
            find_files_for_module(root, "widget", &config),
            vec![root.join("src/widget/index.rs").to_string_lossy()]
        );
        assert_eq!(
            find_new_module_sources(root, "widget", &config),
            vec!["src/widget.rs", "src/widget/index.rs"]
        );
        let explicit_dot = SpecSyncConfig {
            source_dirs: vec![".".into()],
            ..SpecSyncConfig::default()
        };
        assert_eq!(find_module_source_files(root, &explicit_dot, root).len(), 2);
        assert_eq!(find_single_source_fallback(root, &explicit_dot), None);
    }

    #[test]
    fn creation_source_selection_root_aliases_deduplicate_exact_files() {
        let temp = TempDir::new().unwrap();
        let root = temp.path();
        fs::write(root.join("lib.rs"), "pub fn library() {}\n").unwrap();
        for alias in [".", "./", "./.", ".//"] {
            let config = SpecSyncConfig {
                source_dirs: vec![alias.into(), "lib.rs".into()],
                ..SpecSyncConfig::default()
            };
            assert_eq!(
                find_single_source_fallback(root, &config).as_deref(),
                Some("lib.rs"),
                "{alias}"
            );
            assert_eq!(
                find_files_for_module(root, "lib", &config),
                vec![root.join("lib.rs").to_string_lossy()],
                "{alias}"
            );
            assert_eq!(
                find_new_module_sources(root, "demo", &config),
                vec!["lib.rs"],
                "{alias}"
            );
        }
    }

    #[test]
    fn creation_source_selection_preserves_explicit_mappings_even_when_empty() {
        let temp = TempDir::new().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("src/widget")).unwrap();
        fs::write(
            root.join("src/widget/index.rs"),
            "pub fn conventional() {}\n",
        )
        .unwrap();
        fs::write(root.join("chosen.rs"), "pub fn chosen() {}\n").unwrap();
        let mut config = SpecSyncConfig::default();
        config.modules.insert(
            "widget".into(),
            crate::types::ModuleDefinition {
                files: vec!["chosen.rs".into()],
                depends_on: vec![],
                owns: vec![],
            },
        );
        assert_eq!(
            find_files_for_module(root, "widget", &config),
            vec![root.join("chosen.rs").to_string_lossy()]
        );
        config.modules.get_mut("widget").unwrap().files = vec!["missing.rs".into()];
        assert!(find_files_for_module(root, "widget", &config).is_empty());
    }

    #[test]
    fn creation_source_selection_honors_filters_and_configured_extensions() {
        let temp = TempDir::new().unwrap();
        let root = temp.path();
        for path in [
            "src/widget/keep.ts",
            "src/widget/skip.ts",
            "src/widget/no.rs",
            "src/widget/a.test.ts",
            "src/widget/private/hidden.ts",
        ] {
            fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
            fs::write(root.join(path), "export const value = 1;\n").unwrap();
        }
        let config = SpecSyncConfig {
            source_dirs: vec!["src".into()],
            source_extensions: vec!["ts".into()],
            exclude_dirs: vec!["private".into()],
            exclude_patterns: vec!["**/skip.ts".into()],
            ..SpecSyncConfig::default()
        };
        assert_eq!(
            find_files_for_module(root, "widget", &config),
            vec![root.join("src/widget/keep.ts").to_string_lossy()]
        );
        assert_eq!(
            find_single_source_fallback(root, &config).as_deref(),
            Some("src/widget/keep.ts")
        );
    }

    #[test]
    fn creation_source_selection_filters_explicit_files_and_extensionless_entries() {
        let temp = TempDir::new().unwrap();
        let root = temp.path();
        for path in ["keep.ts", "skip.ts", "skip.test.ts", "other.rs", "entry"] {
            fs::write(root.join(path), "export const value = 1;\n").unwrap();
        }
        let mut config = SpecSyncConfig {
            source_dirs: vec![
                "keep.ts".into(),
                "skip.ts".into(),
                "skip.test.ts".into(),
                "other.rs".into(),
                "entry".into(),
            ],
            source_extensions: vec!["ts".into()],
            exclude_patterns: vec!["**/skip.ts".into()],
            ..SpecSyncConfig::default()
        };
        assert_eq!(
            find_single_source_fallback(root, &config).as_deref(),
            Some("keep.ts")
        );
        config.include_extensionless = true;
        assert_eq!(find_single_source_fallback(root, &config), None);
        config.modules.insert(
            "chosen".into(),
            crate::types::ModuleDefinition {
                files: vec![
                    "keep.ts".into(),
                    "skip.ts".into(),
                    "skip.test.ts".into(),
                    "other.rs".into(),
                ],
                depends_on: vec![],
                owns: vec![],
            },
        );
        assert_eq!(
            find_files_for_module(root, "chosen", &config),
            vec![root.join("keep.ts").to_string_lossy()]
        );
    }

    #[test]
    fn creation_source_selection_refuses_escaped_mapping() {
        let temp = TempDir::new().unwrap();
        let root = temp.path().join("project");
        fs::create_dir(&root).unwrap();
        let outside = temp.path().join("outside.rs");
        fs::write(&outside, "pub fn outside() {}\n").unwrap();
        for path in [
            "../outside.rs".to_string(),
            outside.to_string_lossy().into_owned(),
        ] {
            let mut config = SpecSyncConfig {
                source_dirs: vec![path.clone()],
                ..SpecSyncConfig::default()
            };
            config.modules.insert(
                "outside".into(),
                crate::types::ModuleDefinition {
                    files: vec![path],
                    depends_on: vec![],
                    owns: vec![],
                },
            );
            assert!(find_files_for_module(&root, "outside", &config).is_empty());
            assert_eq!(find_single_source_fallback(&root, &config), None);
        }
    }

    #[cfg(unix)]
    #[test]
    fn creation_source_selection_refuses_symlink_files_parents_and_special_files() {
        use std::os::unix::fs::symlink;
        let temp = TempDir::new().unwrap();
        let root = temp.path().join("project");
        fs::create_dir(&root).unwrap();
        fs::create_dir(temp.path().join("outside")).unwrap();
        fs::write(
            temp.path().join("outside/payload.rs"),
            "pub fn outside() {}\n",
        )
        .unwrap();
        fs::write(root.join("real.rs"), "pub fn real() {}\n").unwrap();
        symlink(
            temp.path().join("outside/payload.rs"),
            root.join("external.rs"),
        )
        .unwrap();
        symlink(root.join("real.rs"), root.join("internal.rs")).unwrap();
        symlink(temp.path().join("outside"), root.join("linked")).unwrap();
        let fifo = std::ffi::CString::new(root.join("pipe.rs").to_str().unwrap()).unwrap();
        // A named pipe must be rejected from metadata without opening/blocking.
        assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
        for path in ["external.rs", "internal.rs", "linked/payload.rs", "pipe.rs"] {
            let mut config = SpecSyncConfig {
                source_dirs: vec![path.into()],
                ..SpecSyncConfig::default()
            };
            config.modules.insert(
                "chosen".into(),
                crate::types::ModuleDefinition {
                    files: vec![path.into()],
                    depends_on: vec![],
                    owns: vec![],
                },
            );
            assert!(
                find_files_for_module(&root, "chosen", &config).is_empty(),
                "{path}"
            );
            assert_eq!(find_single_source_fallback(&root, &config), None, "{path}");
        }
    }

    // ── detect_primary_language ─────────────────────────────────────

    #[test]
    fn detect_language_rust() {
        let files = vec!["src/main.rs".to_string(), "src/lib.rs".to_string()];
        assert_eq!(detect_primary_language(&files), Some(Language::Rust));
    }

    #[test]
    fn detect_language_typescript() {
        let files = vec![
            "src/app.ts".to_string(),
            "src/util.ts".to_string(),
            "src/types.tsx".to_string(),
        ];
        assert_eq!(detect_primary_language(&files), Some(Language::TypeScript));
    }

    #[test]
    fn detect_language_python() {
        let files = vec!["app.py".to_string(), "models.py".to_string()];
        assert_eq!(detect_primary_language(&files), Some(Language::Python));
    }

    #[test]
    fn detect_language_go() {
        let files = vec!["main.go".to_string()];
        assert_eq!(detect_primary_language(&files), Some(Language::Go));
    }

    #[test]
    fn detect_language_mixed_majority_wins() {
        let files = vec![
            "src/main.rs".to_string(),
            "src/lib.rs".to_string(),
            "src/utils.rs".to_string(),
            "build.py".to_string(),
        ];
        assert_eq!(detect_primary_language(&files), Some(Language::Rust));
    }

    #[test]
    fn detect_language_empty() {
        let files: Vec<String> = vec![];
        assert_eq!(detect_primary_language(&files), None);
    }

    #[test]
    fn detect_language_unknown_extensions() {
        let files = vec!["data.csv".to_string(), "readme.md".to_string()];
        assert_eq!(detect_primary_language(&files), None);
    }

    // ── language_template ──────────────────────────────────────────

    #[test]
    fn template_rust_has_structs_enums_section() {
        let t = language_template(Language::Rust);
        assert!(t.contains("### Structs & Enums"));
        assert!(t.contains("### Traits"));
        assert!(t.contains("Crate/Module"));
    }

    #[test]
    fn template_swift_has_protocols_section() {
        let t = language_template(Language::Swift);
        assert!(t.contains("### Protocols"));
        assert!(t.contains("### Types"));
    }

    #[test]
    fn template_go_has_package_terminology() {
        let t = language_template(Language::Go);
        assert!(t.contains("package"));
    }

    #[test]
    fn template_kotlin_has_classes_interfaces() {
        let t = language_template(Language::Kotlin);
        assert!(t.contains("### Classes & Interfaces"));
    }

    #[test]
    fn template_python_has_classes() {
        let t = language_template(Language::Python);
        assert!(t.contains("### Classes"));
    }

    #[test]
    fn template_typescript_uses_default() {
        let t = language_template(Language::TypeScript);
        // TypeScript falls through to DEFAULT_TEMPLATE
        assert!(t.contains("### Exported Functions"));
        assert!(t.contains("### Exported Types"));
    }

    /// A language with a template of its own, missing from `TEMPLATE_LANGUAGES`, would have its
    /// scaffolded sections read as somebody's text.
    #[test]
    fn every_built_in_template_section_is_recognized_as_scaffold_text() {
        for extension in [
            "ts", "rs", "go", "py", "swift", "kt", "java", "cs", "dart", "php", "rb", "yaml", "c",
            "cpp", "scala", "cr", "nim", "erl", "ex", "pl", "lisp", "hs", "lua", "r", "ml",
            "groovy", "fs", "clj", "d", "m", "sh", "ps1", "vala", "gd",
        ] {
            let language = Language::from_extension(extension).expect(extension);
            let template = language_template(language);
            for section in template.split("\n## ").skip(1) {
                let (name, body) = section.split_once('\n').unwrap();
                assert!(is_scaffold_section(name, body), "{extension}: {name}");
                assert!(
                    is_scaffold_section(name, &body.replace('\n', "\r\n")),
                    "{extension}: {name} with CRLF"
                );
            }
        }
    }

    #[test]
    fn one_edited_word_is_not_scaffold_text() {
        let purpose =
            "Document this module's responsibility, inputs, outputs, and ownership boundaries.";
        assert!(is_scaffold_section("Purpose", purpose));
        assert!(!is_scaffold_section(
            "Purpose",
            &purpose.replace("module's", "store's")
        ));
        assert!(!is_scaffold_section(
            "Purpose",
            &format!("{purpose}\n\nSigns people in.")
        ));
        // Template text under another heading was put there by a person.
        assert!(!is_scaffold_section("Invariants", purpose));
        assert!(!is_scaffold_section("Purpose", "None."));

        let generated = populate_public_api_table(DEFAULT_TEMPLATE, &["a".into(), "b".into()]);
        let api = template_section(&generated, "Public API").unwrap();
        assert!(is_scaffold_section("Public API", api));
        assert!(!is_scaffold_section(
            "Public API",
            &api.replacen(EXPORT_ROW_PLACEHOLDER, "Starts it.", 1)
        ));
    }

    // ── generate_spec (template-based) ─────────────────────────────

    #[test]
    fn generate_spec_fills_module_name() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let specs_dir = root.join("specs");
        fs::create_dir_all(&specs_dir).unwrap();

        let src_dir = root.join("src");
        fs::create_dir_all(&src_dir).unwrap();
        fs::write(src_dir.join("auth.rs"), "pub fn login() {}").unwrap();

        let files = vec![src_dir.join("auth.rs").to_string_lossy().to_string()];
        let spec = generate_spec("auth", &files, root, &specs_dir, &SpecSyncConfig::default());

        assert!(spec.contains("module: auth"));
        assert!(spec.contains("# Auth"));
        assert!(spec.contains("version: 1"));
        assert!(spec.contains("status: draft"));
    }

    #[test]
    fn generate_spec_hyphenated_name_title_case() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let specs_dir = root.join("specs");
        fs::create_dir_all(&specs_dir).unwrap();

        let spec = generate_spec(
            "api-gateway",
            &[],
            root,
            &specs_dir,
            &SpecSyncConfig::default(),
        );
        assert!(spec.contains("# Api Gateway"));
        assert!(spec.contains("module: api-gateway"));
    }

    #[test]
    fn generate_spec_uses_custom_template() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let specs_dir = root.join("specs");
        fs::create_dir_all(&specs_dir).unwrap();

        let custom_template = "---\nmodule: module-name\nversion: 1\nstatus: draft\nfiles: []\ndb_tables: []\ndepends_on: []\n---\n\n# Module Name\n\n## Purpose\n\nCustom template marker\n";
        fs::write(specs_dir.join("_template.spec.md"), custom_template).unwrap();

        let spec = generate_spec("my-mod", &[], root, &specs_dir, &SpecSyncConfig::default());
        assert!(spec.contains("Custom template marker"));
        assert!(spec.contains("module: my-mod"));
    }

    #[test]
    fn scoped_module_generation_entry_points_preserve_identity_and_leaf_paths() {
        for quiet in [false, true] {
            let tmp = TempDir::new().unwrap();
            let root = tmp.path();
            fs::create_dir(root.join("src")).unwrap();
            fs::write(root.join("package.json"), r#"{"name":"@scope/demo"}"#).unwrap();
            fs::write(
                root.join("src/index.ts"),
                "export function scopedExport() {}\n",
            )
            .unwrap();
            let config = SpecSyncConfig::default();
            let report = crate::validator::compute_coverage_checked(root, &[], &config).unwrap();
            let outcome = if quiet {
                generate_specs_for_unspecced_modules_paths(root, &report, &config)
            } else {
                generate_specs_for_unspecced_modules(root, &report, &config)
            };
            assert_eq!(outcome.generated_paths, ["specs/@scope/demo/demo.spec.md"]);
            let content = fs::read_to_string(root.join(&outcome.generated_paths[0])).unwrap();
            let yaml: serde_json::Value =
                serde_saphyr::from_str(content.split("---").nth(1).unwrap()).unwrap();
            assert_eq!(yaml["module"], "@scope/demo");
        }
        let tmp = TempDir::new().unwrap();
        generate_companion_files_for_spec(tmp.path(), tmp.path(), "@scope/demo", true);
        assert_eq!(
            fs::read_to_string(tmp.path().join("context.md")).unwrap(),
            generated_context_scaffold("@scope/demo")
        );
        for name in ["tasks", "context", "requirements", "testing", "design"] {
            assert!(
                fs::read_to_string(tmp.path().join(format!("{name}.md")))
                    .unwrap()
                    .contains("spec: demo.spec.md")
            );
        }
        fs::write(
            tmp.path().join("testing.md"),
            "spec: {module}.spec.md\nCustom {module}",
        )
        .unwrap();
        let output = TempDir::new().unwrap();
        generate_companion_files_from_template(
            output.path(),
            output.path(),
            "@scope/demo",
            tmp.path(),
            false,
        );
        assert!(
            fs::read_to_string(output.path().join("testing.md"))
                .unwrap()
                .contains("spec: demo.spec.md\nCustom @scope/demo")
        );
    }

    #[test]
    fn generation_entry_points_use_retained_cargo_mapping_without_rediscovery() {
        for quiet in [false, true] {
            let tmp = TempDir::new().unwrap();
            let root = tmp.path();
            fs::create_dir(root.join("src")).unwrap();
            fs::write(
                root.join("Cargo.toml"),
                "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
            )
            .unwrap();
            fs::write(root.join("src/lib.rs"), "pub fn add() {}\n").unwrap();
            let config = SpecSyncConfig::default();
            let report = crate::validator::compute_coverage_checked(root, &[], &config).unwrap();
            assert_eq!(report.manifest_module_paths["demo"], ["src"]);
            fs::write(root.join("Cargo.toml"), "malformed after coverage\n").unwrap();

            let outcome = if quiet {
                generate_specs_for_unspecced_modules_paths(root, &report, &config)
            } else {
                generate_specs_for_unspecced_modules(root, &report, &config)
            };
            assert_eq!(outcome.generated_paths, ["specs/demo/demo.spec.md"]);
            assert!(outcome.skipped_no_files.is_empty());
            let content = fs::read_to_string(root.join(&outcome.generated_paths[0])).unwrap();
            assert!(content.contains("  - src/lib.rs"));
            assert!(content.contains("`add`"));
        }
    }

    #[test]
    fn cargo_mapping_preserves_configuration_and_batch_named_module_boundaries() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("src/utils")).unwrap();
        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();
        for file in [
            "src/lib.rs",
            "src/main.rs",
            "src/helper.rs",
            "src/utils/mod.rs",
        ] {
            fs::write(root.join(file), "pub fn example() {}\n").unwrap();
        }
        let mut config = SpecSyncConfig {
            source_dirs: vec!["./src".into()],
            ..SpecSyncConfig::default()
        };
        let mut report = crate::validator::compute_coverage_checked(root, &[], &config).unwrap();
        // Batch selection narrows modules, but must retain named-file boundaries.
        report.unspecced_modules = vec!["demo".into()];
        assert_eq!(
            module_files_from_coverage(&report, "demo", &config),
            ["src/lib.rs", "src/main.rs"]
        );
        config.modules.insert(
            "demo".into(),
            crate::types::ModuleDefinition {
                files: vec!["src/helper.rs".into()],
                depends_on: Vec::new(),
                owns: Vec::new(),
            },
        );
        assert_eq!(
            module_files_from_coverage(&report, "demo", &config),
            ["src/helper.rs"]
        );
        assert!(module_files_from_coverage(&report, "ghost", &config).is_empty());
    }

    #[test]
    fn manifest_bindings_choose_nearest_root_and_stable_shared_owner_before_batch_filtering() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("src/nested")).unwrap();
        for file in [
            "src/lib.rs",
            "src/main.rs",
            "src/nested/lib.rs",
            "src/zeta.rs",
        ] {
            fs::write(root.join(file), "pub fn example() {}\n").unwrap();
        }
        let mut config = SpecSyncConfig::default();
        let mut report = crate::validator::compute_coverage_checked(root, &[], &config).unwrap();
        report.unspecced_modules = vec![
            "zeta".into(),
            "alpha".into(),
            "nested".into(),
            "server".into(),
        ];
        report.manifest_module_paths = [
            ("zeta".into(), vec!["./src".into()]),
            ("alpha".into(), vec!["src".into()]),
            ("nested".into(), vec!["src/nested".into()]),
            ("server".into(), vec!["src/main.rs".into()]),
        ]
        .into_iter()
        .collect();
        let bindings = module_file_bindings_from_coverage(&report, &config);
        assert_eq!(bindings["alpha"], ["src/lib.rs"]);
        assert_eq!(bindings["nested"], ["src/nested/lib.rs"]);
        assert_eq!(bindings["server"], ["src/main.rs"]);
        assert_eq!(bindings["zeta"], ["src/zeta.rs"]);
        report.unspecced_modules.reverse();
        assert_eq!(
            module_file_bindings_from_coverage(&report, &config),
            bindings
        );

        report.unspecced_modules = vec!["zeta".into()];
        assert_eq!(
            module_files_from_coverage(&report, "zeta", &config),
            ["src/lib.rs", "src/zeta.rs"]
        );
        config.modules.insert(
            "zeta".into(),
            crate::types::ModuleDefinition {
                files: vec!["src/planned.rs".into()],
                depends_on: Vec::new(),
                owns: Vec::new(),
            },
        );
        assert!(module_files_from_coverage(&report, "zeta", &config).is_empty());
    }

    #[test]
    fn retained_generation_uses_custom_template_for_configured_module() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("specs")).unwrap();
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/custom.rs"), "pub fn custom() {}\n").unwrap();
        fs::write(
            root.join("specs/_template.spec.md"),
            "---\nmodule: module-name\nversion: 1\nstatus: draft\nfiles: []\ndb_tables: []\ndepends_on: []\n---\n\n# Module Name\n\n## Purpose\n\nRetained custom template marker\n",
        )
        .unwrap();

        let report = CoverageReport {
            total_source_files: 1,
            specced_file_count: 0,
            unspecced_files: vec!["src/custom.rs".to_string()],
            unspecced_modules: vec!["configured".to_string()],
            total_loc: 1,
            specced_loc: 0,
            unspecced_file_loc: vec![("src/custom.rs".to_string(), 1)],
            missing_files: Vec::new(),
            skipped_links: Vec::new(),
            manifest_notices: Vec::new(),
            manifest_module_paths: std::collections::HashMap::new(),
        };
        let mut config = SpecSyncConfig::default();
        config.modules.insert(
            "configured".to_string(),
            crate::types::ModuleDefinition {
                files: vec!["src/custom.rs".to_string()],
                depends_on: vec![],
                owns: vec![],
            },
        );
        let project =
            Dir::open_ambient_dir(root, cap_std::ambient_authority()).expect("open retained root");

        let outcome =
            generate_specs_for_unspecced_modules_retained(&project, root, &report, &config, false)
                .expect("retained generation succeeds");

        assert_eq!(
            outcome.generated_paths,
            ["specs/configured/configured.spec.md"]
        );
        let generated = fs::read_to_string(root.join(&outcome.generated_paths[0])).unwrap();
        assert!(generated.contains("Retained custom template marker"));
        assert!(generated.contains("module: configured"));
        assert!(generated.contains("  - src/custom.rs"));
    }

    #[test]
    fn generate_spec_rust_files_use_rust_template() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let specs_dir = root.join("specs");
        fs::create_dir_all(&specs_dir).unwrap();

        let files = vec!["src/parser.rs".to_string()];
        let spec = generate_spec(
            "parser",
            &files,
            root,
            &specs_dir,
            &SpecSyncConfig::default(),
        );
        // Should use Rust template (no custom template file exists)
        assert!(spec.contains("### Structs & Enums"));
    }

    // ── companion file templates ───────────────────────────────────

    #[test]
    fn tasks_template_has_required_sections() {
        assert!(TASKS_TEMPLATE.contains("## Tasks"));
        assert!(TASKS_TEMPLATE.contains("## Gaps"));
        assert!(TASKS_TEMPLATE.contains("## Review Sign-offs"));
        assert!(TASKS_TEMPLATE.contains("{module}"));
    }

    #[test]
    fn requirements_template_has_required_sections() {
        assert!(REQUIREMENTS_TEMPLATE.contains("## User Stories"));
        assert!(REQUIREMENTS_TEMPLATE.contains("## Acceptance Criteria"));
        assert!(REQUIREMENTS_TEMPLATE.contains("## Constraints"));
        assert!(REQUIREMENTS_TEMPLATE.contains("## Out of Scope"));
    }

    #[test]
    fn context_template_has_required_sections() {
        assert!(CONTEXT_TEMPLATE.contains("## Key Decisions"));
        assert!(CONTEXT_TEMPLATE.contains("## Files to Read First"));
        assert!(CONTEXT_TEMPLATE.contains("## Current Status"));
        assert!(CONTEXT_TEMPLATE.contains("## Notes"));
    }

    #[test]
    fn testing_template_has_required_sections() {
        assert!(TESTING_TEMPLATE.contains("## Automated Testing"));
        assert!(TESTING_TEMPLATE.contains("## Manual Testing"));
        assert!(TESTING_TEMPLATE.contains("## Edge Cases & Boundary Conditions"));
        assert!(TESTING_TEMPLATE.contains("{module}"));
    }

    #[test]
    fn design_template_has_required_sections() {
        assert!(DESIGN_TEMPLATE.contains("## Layout"));
        assert!(DESIGN_TEMPLATE.contains("## Components"));
        assert!(DESIGN_TEMPLATE.contains("## Tokens"));
        assert!(DESIGN_TEMPLATE.contains("## Assets"));
        assert!(DESIGN_TEMPLATE.contains("{module}"));
        assert!(DESIGN_TEMPLATE.contains("sources:"));
    }

    #[test]
    fn default_template_has_all_required_sections() {
        assert!(DEFAULT_TEMPLATE.contains("## Purpose"));
        assert!(DEFAULT_TEMPLATE.contains("## Public API"));
        assert!(DEFAULT_TEMPLATE.contains("## Invariants"));
        assert!(DEFAULT_TEMPLATE.contains("## Behavioral Examples"));
        assert!(DEFAULT_TEMPLATE.contains("## Error Cases"));
        assert!(DEFAULT_TEMPLATE.contains("## Dependencies"));
        assert!(DEFAULT_TEMPLATE.contains("## Change Log"));
    }

    // ── generate_companion_files ───────────────────────────────────

    /// Verifies REQ-generator-010. A companion was guarded by `exists()`, which a dangling link
    /// passes, and the spec directory can be a link: nothing is created outside the project, the
    /// other companions are still created, and an existing one keeps its content.
    #[cfg(unix)]
    #[test]
    fn companion_files_are_never_created_through_a_link_that_leaves_the_project() {
        use std::os::unix::fs::symlink;
        let tmp = TempDir::new().unwrap();
        let root = tmp.path().join("project");
        let outside = tmp.path().join("outside");
        let spec_dir = root.join("specs/auth");
        fs::create_dir_all(&spec_dir).unwrap();
        fs::create_dir_all(outside.join("elsewhere")).unwrap();
        symlink("../../../outside/planted.md", spec_dir.join("tasks.md")).unwrap();
        fs::write(spec_dir.join("context.md"), "mine\n").unwrap();

        generate_companion_files_for_spec(&root, &spec_dir, "auth", false);

        assert!(
            !outside.join("planted.md").exists(),
            "a companion was created at a dangling link's target"
        );
        assert!(spec_dir.join("requirements.md").is_file());
        assert!(spec_dir.join("testing.md").is_file());
        assert_eq!(
            fs::read_to_string(spec_dir.join("context.md")).unwrap(),
            "mine\n"
        );

        symlink("../../outside/elsewhere", root.join("specs/billing")).unwrap();
        generate_companion_files_for_spec(&root, &root.join("specs/billing"), "billing", true);
        generate_companion_files_from_template(
            &root,
            &root.join("specs/billing"),
            "billing",
            &root.join("no-templates"),
            true,
        );
        assert_eq!(
            fs::read_dir(outside.join("elsewhere")).unwrap().count(),
            0,
            "companions were created in a directory outside the project"
        );
    }

    #[test]
    fn companion_files_created_when_absent() {
        let tmp = TempDir::new().unwrap();
        let spec_dir = tmp.path();

        generate_companion_files(spec_dir, spec_dir, "auth", false);

        assert!(spec_dir.join("tasks.md").exists());
        assert!(spec_dir.join("context.md").exists());
        assert!(spec_dir.join("requirements.md").exists());
        assert!(spec_dir.join("testing.md").exists());
        // design.md should NOT be created when design_enabled is false
        assert!(!spec_dir.join("design.md").exists());

        let tasks = fs::read_to_string(spec_dir.join("tasks.md")).unwrap();
        assert!(tasks.contains("spec: auth.spec.md"));

        let reqs = fs::read_to_string(spec_dir.join("requirements.md")).unwrap();
        assert!(reqs.contains("spec: auth.spec.md"));

        let testing = fs::read_to_string(spec_dir.join("testing.md")).unwrap();
        assert!(testing.contains("spec: auth.spec.md"));
        assert!(testing.contains("## Automated Testing"));
    }

    #[test]
    fn companion_files_created_with_design_enabled() {
        let tmp = TempDir::new().unwrap();
        let spec_dir = tmp.path();

        generate_companion_files(spec_dir, spec_dir, "auth", true);

        assert!(spec_dir.join("tasks.md").exists());
        assert!(spec_dir.join("context.md").exists());
        assert!(spec_dir.join("requirements.md").exists());
        assert!(spec_dir.join("testing.md").exists());
        assert!(spec_dir.join("design.md").exists());

        let design = fs::read_to_string(spec_dir.join("design.md")).unwrap();
        assert!(design.contains("spec: auth.spec.md"));
        assert!(design.contains("## Layout"));
        assert!(design.contains("## Components"));
        assert!(design.contains("## Tokens"));
        assert!(design.contains("## Assets"));
    }

    #[test]
    fn companion_files_not_overwritten() {
        let tmp = TempDir::new().unwrap();
        let spec_dir = tmp.path();

        fs::write(spec_dir.join("tasks.md"), "existing content").unwrap();
        fs::write(spec_dir.join("testing.md"), "existing tests").unwrap();
        fs::write(spec_dir.join("design.md"), "existing design").unwrap();
        generate_companion_files(spec_dir, spec_dir, "auth", true);

        let tasks = fs::read_to_string(spec_dir.join("tasks.md")).unwrap();
        assert_eq!(tasks, "existing content");
        let testing = fs::read_to_string(spec_dir.join("testing.md")).unwrap();
        assert_eq!(testing, "existing tests");
        let design = fs::read_to_string(spec_dir.join("design.md")).unwrap();
        assert_eq!(design, "existing design");
    }

    #[test]
    fn companion_files_from_template_uses_custom_testing() {
        let tmp = TempDir::new().unwrap();
        let spec_dir = tmp.path();
        let template_dir = tmp.path().join("templates");
        fs::create_dir_all(&template_dir).unwrap();

        let custom =
            "---\nspec: {module}.spec.md\n---\n\n## Custom Tests\n\nCustom testing template\n";
        fs::write(template_dir.join("testing.md"), custom).unwrap();

        generate_companion_files_from_template(spec_dir, spec_dir, "auth", &template_dir, false);

        let testing = fs::read_to_string(spec_dir.join("testing.md")).unwrap();
        assert!(testing.contains("Custom testing template"));
        assert!(testing.contains("spec: auth.spec.md"));
    }

    #[test]
    fn companion_files_from_template_falls_back_for_testing() {
        let tmp = TempDir::new().unwrap();
        let spec_dir = tmp.path();
        let template_dir = tmp.path().join("templates");
        fs::create_dir_all(&template_dir).unwrap();
        // No testing.md in template dir — should fall back to built-in

        generate_companion_files_from_template(spec_dir, spec_dir, "auth", &template_dir, false);

        let testing = fs::read_to_string(spec_dir.join("testing.md")).unwrap();
        assert!(testing.contains("## Automated Testing"));
        assert!(testing.contains("spec: auth.spec.md"));
    }

    #[test]
    fn companion_files_from_template_uses_custom_design() {
        let tmp = TempDir::new().unwrap();
        let spec_dir = tmp.path();
        let template_dir = tmp.path().join("templates");
        fs::create_dir_all(&template_dir).unwrap();

        let custom =
            "---\nspec: {module}.spec.md\nsources: []\n---\n\n## Custom Design\n\nCustom layout\n";
        fs::write(template_dir.join("design.md"), custom).unwrap();

        generate_companion_files_from_template(spec_dir, spec_dir, "auth", &template_dir, true);

        let design = fs::read_to_string(spec_dir.join("design.md")).unwrap();
        assert!(design.contains("Custom layout"));
        assert!(design.contains("spec: auth.spec.md"));
    }

    #[test]
    fn companion_files_from_template_falls_back_for_design() {
        let tmp = TempDir::new().unwrap();
        let spec_dir = tmp.path();
        let template_dir = tmp.path().join("templates");
        fs::create_dir_all(&template_dir).unwrap();

        generate_companion_files_from_template(spec_dir, spec_dir, "auth", &template_dir, true);

        let design = fs::read_to_string(spec_dir.join("design.md")).unwrap();
        assert!(design.contains("## Layout"));
        assert!(design.contains("spec: auth.spec.md"));
    }

    // ── find_files_for_module ──────────────────────────────────────

    #[test]
    fn find_files_flat_module() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let src_dir = root.join("src");
        fs::create_dir_all(&src_dir).unwrap();
        fs::write(src_dir.join("auth.rs"), "pub fn login() {}").unwrap();
        fs::write(src_dir.join("other.rs"), "pub fn other() {}").unwrap();

        let config = SpecSyncConfig::default();
        let files = find_files_for_module(root, "auth", &config);
        assert_eq!(files.len(), 1);
        assert!(files[0].contains("auth.rs"));
    }

    #[test]
    fn find_files_subdir_module() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let mod_dir = root.join("src").join("auth");
        fs::create_dir_all(&mod_dir).unwrap();
        fs::write(mod_dir.join("service.ts"), "export function login() {}").unwrap();
        fs::write(mod_dir.join("types.ts"), "export interface User {}").unwrap();

        let config = SpecSyncConfig {
            source_extensions: vec!["ts".to_string()],
            ..SpecSyncConfig::default()
        };
        let files = find_files_for_module(root, "auth", &config);
        assert_eq!(files.len(), 2);
    }

    #[test]
    fn find_files_excludes_test_files() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let src_dir = root.join("src");
        fs::create_dir_all(&src_dir).unwrap();
        fs::write(src_dir.join("auth.ts"), "export function login() {}").unwrap();
        fs::write(src_dir.join("auth.test.ts"), "test('login', () => {})").unwrap();

        let config = SpecSyncConfig {
            source_extensions: vec!["ts".to_string()],
            ..SpecSyncConfig::default()
        };
        let files = find_files_for_module(root, "auth", &config);
        assert_eq!(files.len(), 1);
        assert!(!files[0].contains("test"));
    }

    #[test]
    fn find_files_no_match() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let src_dir = root.join("src");
        fs::create_dir_all(&src_dir).unwrap();
        fs::write(src_dir.join("other.rs"), "fn other() {}").unwrap();

        let config = SpecSyncConfig::default();
        let files = find_files_for_module(root, "nonexistent", &config);
        assert!(files.is_empty());
    }

    // ── find_single_source_fallback ────────────────────────────────

    #[test]
    fn single_source_fallback_returns_only_file() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let src_dir = root.join("src");
        fs::create_dir_all(&src_dir).unwrap();
        fs::write(src_dir.join("lib.rs"), "pub fn greet() {}").unwrap();

        let config = SpecSyncConfig::default();
        let file = find_single_source_fallback(root, &config);
        assert_eq!(file.as_deref(), Some("src/lib.rs"));
    }

    #[test]
    fn single_source_fallback_ambiguous_returns_none() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let src_dir = root.join("src");
        fs::create_dir_all(&src_dir).unwrap();
        fs::write(src_dir.join("lib.rs"), "pub fn greet() {}").unwrap();
        fs::write(src_dir.join("util.rs"), "pub fn helper() {}").unwrap();

        let config = SpecSyncConfig::default();
        assert_eq!(find_single_source_fallback(root, &config), None);
    }

    #[test]
    fn single_source_fallback_ignores_test_files() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let src_dir = root.join("src");
        fs::create_dir_all(&src_dir).unwrap();
        fs::write(src_dir.join("lib.ts"), "export function greet() {}").unwrap();
        fs::write(src_dir.join("lib.test.ts"), "test('greet', () => {})").unwrap();

        let config = SpecSyncConfig {
            source_extensions: vec!["ts".to_string()],
            ..SpecSyncConfig::default()
        };
        let file = find_single_source_fallback(root, &config);
        assert_eq!(file.as_deref(), Some("src/lib.ts"));
    }

    #[test]
    fn single_source_fallback_empty_project_returns_none() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("src")).unwrap();

        let config = SpecSyncConfig::default();
        assert_eq!(find_single_source_fallback(root, &config), None);
    }

    #[test]
    fn find_files_user_defined_module() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let src_dir = root.join("src");
        fs::create_dir_all(&src_dir).unwrap();
        fs::write(src_dir.join("foo.rs"), "pub fn foo() {}").unwrap();
        fs::write(src_dir.join("bar.rs"), "pub fn bar() {}").unwrap();

        let mut config = SpecSyncConfig::default();
        config.modules.insert(
            "my-module".to_string(),
            crate::types::ModuleDefinition {
                files: vec!["src/foo.rs".to_string(), "src/bar.rs".to_string()],
                depends_on: vec![],
                owns: vec![],
            },
        );
        let files = find_files_for_module(root, "my-module", &config);
        assert_eq!(files.len(), 2);
    }

    #[test]
    fn find_files_user_defined_module_expands_directories() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let module_dir = root.join("src/widget");
        fs::create_dir_all(&module_dir).unwrap();
        fs::write(module_dir.join("one.ts"), "export const one = 1;\n").unwrap();
        fs::write(module_dir.join("two.ts"), "export const two = 2;\n").unwrap();

        let mut config = SpecSyncConfig {
            source_extensions: vec!["ts".to_string()],
            ..SpecSyncConfig::default()
        };
        config.modules.insert(
            "widget".to_string(),
            crate::types::ModuleDefinition {
                files: vec!["src/widget".to_string()],
                depends_on: vec![],
                owns: vec![],
            },
        );

        let files = find_files_for_module(root, "widget", &config);
        assert_eq!(files.len(), 2, "{files:?}");
        assert!(files.iter().all(|file| file.ends_with(".ts")));
    }

    // ── #421 regression: generators must emit self-valid specs ─────────

    #[test]
    fn generate_spec_empty_files_emits_valid_empty_list() {
        // A bare `files:` (YAML null) fails the tool's own frontmatter
        // validation; generators must emit `files: []` instead.
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let specs_dir = root.join("specs");
        fs::create_dir_all(&specs_dir).unwrap();

        let spec = generate_spec("ghost", &[], root, &specs_dir, &SpecSyncConfig::default());
        assert!(spec.contains("files: []"), "{spec}");
        let parsed = crate::parser::parse_frontmatter(&spec).expect("frontmatter parses");
        assert!(parsed.frontmatter.files.is_empty());
    }

    #[test]
    fn generate_spec_prepopulates_public_api_from_exports() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let specs_dir = root.join("specs");
        fs::create_dir_all(&specs_dir).unwrap();
        let src_dir = root.join("src");
        fs::create_dir_all(&src_dir).unwrap();
        fs::write(
            src_dir.join("auth.rs"),
            "pub fn login() {}\npub fn logout() {}\n",
        )
        .unwrap();

        let files = vec!["src/auth.rs".to_string()];
        let spec = generate_spec("auth", &files, root, &specs_dir, &SpecSyncConfig::default());
        assert!(spec.contains("| `login` |"), "{spec}");
        assert!(spec.contains("| `logout` |"), "{spec}");

        // The populated table is visible to the spec symbol scanner.
        let parsed = crate::parser::parse_frontmatter(&spec).unwrap();
        let symbols = crate::parser::get_spec_symbols(&parsed.body);
        assert!(symbols.iter().any(|s| s == "login"), "{symbols:?}");
    }

    /// The scaffolded Public API table must describe the configured export
    /// surface. Hard-coding the member surface here wrote rows for symbols that
    /// `check` does not recognize as exports under `export_level = "type"`, so
    /// the generator handed back a spec its own validator rejects (#474).
    #[test]
    fn generate_spec_prepopulates_from_configured_export_level() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let specs_dir = root.join("specs");
        fs::create_dir_all(&specs_dir).unwrap();
        let src_dir = root.join("src");
        fs::create_dir_all(&src_dir).unwrap();
        fs::write(
            src_dir.join("Profile.kt"),
            "package com.example.tool\n\ndata class Profile(\n    val id: String,\n    val name: String,\n)\n\nclass ProfileCatalog {\n    fun find(id: String): Profile = TODO()\n}\n",
        )
        .unwrap();
        let files = vec!["src/Profile.kt".to_string()];

        let type_config = SpecSyncConfig {
            export_level: crate::types::ExportLevel::Type,
            ..SpecSyncConfig::default()
        };
        let typed = generate_spec("tool", &files, root, &specs_dir, &type_config);
        assert!(typed.contains("| `Profile` |"), "{typed}");
        assert!(typed.contains("| `ProfileCatalog` |"), "{typed}");
        assert!(!typed.contains("| `id` |"), "{typed}");
        assert!(!typed.contains("| `find` |"), "{typed}");

        // Control: the members are extractable, and a member-level project still
        // gets rows for them.
        let member = generate_spec("tool", &files, root, &specs_dir, &SpecSyncConfig::default());
        assert!(member.contains("| `id` |"), "{member}");
        assert!(member.contains("| `find` |"), "{member}");
    }

    #[test]
    fn custom_template_prepopulates_public_api_from_exports() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let template_dir = root.join("templates");
        fs::create_dir_all(&template_dir).unwrap();
        fs::write(template_dir.join("spec.md"), DEFAULT_TEMPLATE).unwrap();
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/auth.ts"), "export function login() {}\n").unwrap();

        let files = vec!["src/auth.ts".to_string()];
        let spec = generate_spec_from_custom_template(
            &template_dir,
            "auth",
            &files,
            root,
            &SpecSyncConfig::default(),
        );

        assert!(spec.contains("| `login` |"), "{spec}");
    }

    #[test]
    fn populate_public_api_table_no_exports_is_noop() {
        let spec = "## Public API\n\nempty\n";
        assert_eq!(populate_public_api_table(spec, &[]), spec);
    }

    #[test]
    fn populate_public_api_table_preserves_dollar_prefixed_exports() {
        let spec = "## Public API\n\n";
        let rendered = populate_public_api_table(spec, &["$value".to_string()]);
        assert!(rendered.contains("| `$value` |"), "{rendered}");
    }

    #[test]
    fn confined_generation_path_rejects_escape_and_absolute() {
        let err = confined_generation_path(Path::new("../outside"), "scaffold --dir").unwrap_err();
        assert!(
            err.contains("must remain beneath the retained project root"),
            "{err}"
        );
        let abs = confined_generation_path(Path::new("/tmp/out"), "scaffold --dir").unwrap_err();
        assert!(abs.contains("/tmp/out"), "{abs}");
        let ok = confined_generation_path(Path::new("specs/custom"), "scaffold --dir").unwrap();
        assert_eq!(ok, PathBuf::from("specs/custom"));
    }
}
