---
change: speed-up-strict-check-run-scoped-memos-warm-thread-git-coverage-overlap-t4-validation-record-pools-ring-sha-256-and-one
artifact: delta
module: hash_cache
---

## MODIFIED

### SPEC SECTION Public API

**Exported Constants**

| Name | Description |
|------|-------------|
| `BUILD_FINGERPRINT` | SHA-256 of `src/`, `Cargo.toml`, `Cargo.lock` and `build.rs` as this binary was compiled (from `build.rs`). The validation snapshot digest and the read-cache identity frame it, so neither cache crosses builds (REQ-hash-cache-005, REQ-change-134) |

**Exported Structs**

| Type | Description |
|------|-------------|
| `HashCache` | Persistent file hash storage — maps relative paths to hex SHA-256 digests. Stored as `hashes.json` in the project's local state folder outside the work tree (REQ-hash-cache-009) |
| `ChangeKind` | Enum classifying what changed: `Spec`, `Requirements`, `Companion`, `Source` |
| `ChangeClassification` | Result for one spec — contains `spec_path: PathBuf`, `changes: Vec<ChangeKind>`, and `baseline_known: bool` recording whether the cache held a prior hash |

**Exported Functions**

| Function | Parameters | Returns | Description |
|----------|-----------|---------|-------------|
| `load` | `root: &Path` | `Self` | HashCache: load `hashes.json` from the project's local state folder; returns an empty cache if it is missing, unparseable, a link, not a regular file or over the bound; never looks at `.specsync/hashes.json` in the work tree (REQ-hash-cache-007, REQ-hash-cache-009) |
| `save` | `&self, root: &Path` | `io::Result<()>` | HashCache: write pretty JSON to a new file in the local state folder and rename it over `hashes.json`; fails, writing nothing, when no local state folder can be found or opened (REQ-hash-cache-007, REQ-hash-cache-009) |
| `refusal` | `root: &Path` | `Option<String>` | HashCache: why this project's cache is not used: no local state folder, or what is at `hashes.json` there is a link, not a regular file or over the bound; `None` for a usable or absent cache |
| `cache_path` | `root: &Path` | `Option<PathBuf>` | HashCache: where the project's cache is kept, outside the work tree, for messages; `None` when no local state folder can be found |
| `hash_file` | `root: &Path, path: &Path` | `Option<String>` | HashCache: SHA-256 of a file read through the bounded project read (8 MiB); `None` when it is missing or refused, which the cache treats as changed (REQ-hash-cache-008) |
| `is_changed` | `&self, root: &Path, rel_path: &str` | `bool` | HashCache: true if file is new or hash differs from cached value |
| `has_baseline` | `&self, rel_path: &str` | `bool` | HashCache: whether a prior hash exists, so "changed" can be told apart from "never seen" |
| `update` | `&mut self, root: &Path, rel_path: &str` | `()` | HashCache: recompute and store hash for a file |
| `prune` | `&mut self, root: &Path` | `()` | HashCache: remove entries for files that no longer exist on disk |
| `has` | `&self, kind: ChangeKind` | `bool` | ChangeClassification: true if a specific change kind is present |
| `reportable` | `&self, kind: &ChangeKind` | `bool` | ChangeClassification: whether the change was observed against a real baseline and so is worth reporting rather than merely acting on |
| `classify_changes` | `root: &Path, spec_path: &Path, cache: &HashCache` | `ChangeClassification` | Check spec, companions, and source files for changes |
| `classify_all_changes` | `root: &Path, spec_files: &[PathBuf], cache: &HashCache` | `Vec<ChangeClassification>` | Classify all specs, returns only those with changes |
| `filter_unchanged` | `root: &Path, spec_files: &[PathBuf], cache: &HashCache` | `Vec<PathBuf>` | Return only specs with detected changes |
| `update_cache` | `root: &Path, spec_files: &[PathBuf], cache: &mut HashCache` | `()` | Post-validation: update hashes for all specs, companions, and source files; prune deleted entries |
| `extract_frontmatter_files` | `content: &str` | `Vec<String>` | Quick extraction of `files:` list from YAML frontmatter without full parser |
| `CachedValidationSnapshot` | Cached validation outcome bound to digests |
| `ValidationDiagnostics` | Cached errors/warnings/notices |
| `record_validation_snapshot` | Record warm-cache validation snapshot |
| `build_recorded_snapshot` | Build one spec's recorded snapshot and observed file hashes without touching the cache, so many specs can be recorded in parallel |
| `merge_recorded` | Merge one spec's recorded snapshot (or its removal) and observed hashes into the cache, in order |
| `current_validation_input_digest` | Current validation input digest |
| `replayable_validation_snapshot` | Load replayable snapshot when still valid |
| `has_findings` | Whether a snapshot carries any error, warning, or notice |
