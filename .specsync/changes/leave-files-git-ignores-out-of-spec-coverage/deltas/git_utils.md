---
change: leave-files-git-ignores-out-of-spec-coverage
artifact: delta
module: git_utils
---

## ADDED

### REQUIREMENT REQ-git-utils-ignored-paths-001

`ignored_by_git` SHALL return the untracked paths under the given folders that Git ignores, relative to the project root, naming a wholly ignored folder once and never a tracked path. It SHALL match the folders literally, SHALL work in a project below the repository root, and SHALL return nothing outside a repository or when Git cannot answer.

Acceptance Criteria

- A project folder named `[src]` below the repository root finds `[src]/gen`, ignored by a rule at the repository root.

## MODIFIED

### SPEC SECTION Public API

**Exported Functions**

| Function | Parameters | Returns | Description |
|----------|-----------|---------|-------------|
| `spec_baseline` | `root: &Path, spec_file: &str` | `SpecBaseline` | Resolve the commit a spec's staleness is measured from, distinguishing an untracked spec from a tree with no history. Probes for missing history only when no commit came back, so a healthy repository still costs one `git log` per spec |
| `missing_history` | `root: &Path` | `Option<MissingHistory>` | Whether the tree has committed history to measure staleness against; `None` means history is usable |
| `git_commits_since` | `root: &Path, spec_commit: &str, source_file: &str` | `usize` | Count commits to source_file since a precomputed spec commit hash |
| `source_was_deleted` | `root: &Path, since: &str, path: &str` | `bool` | Whether a cited path was known to git at `since` and is now absent. The single place that question is answered, so every staleness consumer gives the same verdict: a DELETION is a fact git can name a commit for, distinct from a path git never tracked, whose drift is genuinely unknown. Resolves `<rev>:./<path>` relative to the project root, so a project inside a repository subdirectory is answered correctly |
| `is_git_repo` | `root: &Path` | `bool` | Check if a directory is inside a git work tree |
| `has_commits` | `root: &Path` | `bool` | Whether the repository has any history. An unborn `HEAD` is a work tree by every other test, but nothing can be newer or older than a history that does not exist |
| `with_discovery_ceiling` | `ceiling: &Path, f: impl FnOnce() -> R` | `R` | Run `f` so git children spawned on this thread set `GIT_CEILING_DIRECTORIES` to `ceiling` after `env_clear`. Restores the previous slot on return or unwind. Default `git_cmd` does not pin a ceiling |
| `git_cmd` | `root: &Path` | `Command` | Crate-visible `git` spawn: `env_clear`, PATH/locale/home/temp allowlist, `GIT_TERMINAL_PROMPT=0`, `GIT_OPTIONAL_LOCKS=0`, `current_dir(root)`. Ceiling-free unless `with_discovery_ceiling` is in effect |
| `output_after_child_exits` | `command: &mut Command` | `io::Result<Output>` | Collect stdout and stderr and return when the direct child exits. Stdin is the null device, as with `Command::output`. Both output streams are pipes this process owns. After the child is reaped, one finite snapshot of the bytes already queued is kept. A descendant that keeps writing does not delay the return |
| `output_after_child_exits_capped` | `command: &mut Command, stdout_cap: usize` | `io::Result<(Output, bool)>` | `output_after_child_exits` keeping at most `stdout_cap` bytes of stdout and saying whether the child wrote more; the rest is drained so the child never blocks on a full pipe (REQ-git-utils-013) |
| `tracked_by_git` | `root: &Path, relative: &str` | `bool` | Whether Git tracks the path, matched literally, in the index or in `HEAD`, with a clean environment; no outside a repository or without Git (REQ-git-utils-012) |
| `ignored_by_git` | `root: &Path, directories: &[&str]` | `BTreeSet<PathBuf>` | The untracked paths under the given folders that Git ignores, a wholly ignored folder named once; empty outside a repository or without Git (REQ-git-utils-ignored-paths-001) |
| `status_without_inherited_output` | `command: &mut Command` | `io::Result<ExitStatus>` | Run `command` with stdout and stderr on the null device and return when the direct child exits, so a descendant cannot keep the caller's output pipes open |
| `read_pipe_until_stop` | `reader`, `stop: &AtomicBool`, `wake: RawFd`, `cap: usize`, `overflow: &AtomicBool` | `io::Result<Vec<u8>>` | Unix read of one pipe until EOF or until `stop` is set. `stop` is checked between reads. When `stop` is observed, one `FIONREAD` snapshot of the bytes already queued is drained and the function returns. Past `cap`, further bytes are discarded and `overflow` is set |
| `begin_repository_fact_scope` | `root: &Path` | `RepositoryFactScope` | Open a per-thread repository-fact scope for `root` until the guard drops (REQ-git-utils-009). A scope nested in an open scope for the same root starts from what the outer one knows |
| `memoized_repository_fact` | `root: &Path, flavor: &'static str, args: &[&str]` | `Option<MemoizedGitOutput>` | The answer an open scope for `root` already holds for this ref-, object- or config-only query; never answers while a discovery ceiling is pinned |
| `note_repository_git` | `root: &Path, flavor: &'static str, args: &[&str], output: &MemoizedGitOutput` | `()` | Record a completed git answer in every open scope for `root`, or forget every fact when `args` may write. A process that did not exit with a code is never remembered |
| `invalidate_repository_facts` | — | `()` | Forget every memoized fact and close every batch reader on this thread; called after git writes and external processes |
| `repository_fact_seed` | `root: &Path` | `Option<RepositoryFactSeed>` | The facts this thread's open scopes for `root` hold, to seed read-only worker threads (REQ-git-utils-011); `None` with no open scope, live reads or a pinned discovery ceiling |
| `begin_seeded_repository_fact_scope` | `seed: RepositoryFactSeed` | `RepositoryFactScope` | Open a worker thread's scope starting from `seed`: same fact rules, its own memo, never a batch reader (REQ-git-utils-011) |
| `live_repository_reads` | — | `LiveRepositoryReads` | Make every git read on this thread ask git until the guard drops: no memoized fact and no batch reader answers. Race checks hold one, because they read twice to see another process change the repository |
| `is_read_only_git_invocation` | `args: &[&str]` | `bool` | Whether running `args` cannot change a memoized fact, skipping leading `-c key=value` options |
| `batched_git_read` | `root: &Path, flavor: &'static str, command: impl Fn() -> Command, args: &[&str], max_bytes: usize` | `Option<MemoizedGitOutput>` | Answer `show <rev>:<path>` (with or without a trailing `--`) of a blob and single-path `ls-tree --full-tree -z --name-only` from one `git cat-file --batch` child per scope and flavor, with the bytes and status the per-file read gives (REQ-git-utils-010); `None` for any other shape, a non-blob, an object over `max_bytes` or no open scope |

**Exported Types**

| Type | Kind | Description |
|------|------|-------------|
| `SpecBaseline` | enum | `Commit(String)` (measurable), `Untracked` (history exists, spec is not in it — drift is genuinely zero), `Missing(MissingHistory)` (drift is UNKNOWN and must never be reported as zero) |
| `MissingHistory` | enum | `NotARepository` or `NoCommits` — why a tree cannot be asked how far a spec has fallen behind |
| `OutputWake` | struct | Unix self-pipe, created after the child is spawned, that wakes every reader when the direct child has been reaped. Neither reader consumes the wake byte |
| `RepositoryFactSeed` | struct | A copy of the facts a command's open scopes for one root hold, handed to its read-only worker threads |
| `RepositoryFactScope` | struct | Drop guard for one repository-fact scope; lifecycle commands hold one for the CLI command, the project lock and each read scope |
| `MemoizedGitOutput` | struct | Exit status, stdout and stderr of one git answer, memoized or batched |
| `LiveRepositoryReads` | struct | Drop guard returned by `live_repository_reads`; nests, and reads are live while any is held |

**Exported Methods**

| Method | Parameters | Returns | Description |
|--------|-----------|---------|-------------|
| `reason` | `self: MissingHistory` | `&'static str` | Lowercase reason (`not a git repository` / `repository has no commits`), for machine payloads and mid-sentence use |
| `sentence` | `self: MissingHistory` | `&'static str` | Sentence-cased reason (`Not a git repository` / `Repository has no commits`), for the head of a human-readable error line |
| `new` | | `io::Result<OutputWake>` | Open the wake pipe with `FD_CLOEXEC` on both ends |
| `raw_read` | `&self` | `RawFd` | Read end both output readers poll |
| `signal` | `&self, stop: &AtomicBool` | | Store `stop` then write one wake byte |
| `UnmeasurableSpec` | struct | A spec whose staleness could not be measured at all: path, module name, and each unmeasurable file with its reason. Distinct from a fresh spec — a fresh spec was compared and found current, this one had nothing to compare, and counting it fresh spends it against the up-to-date total on evidence never gathered |
| `StaleInfo` | struct | Staleness summary for a single spec: path, module name, max commits behind, per-file details, and any cited files that no longer exist — a spec is stale on a deletion alone, whatever the threshold, and every renderer needs the cause or a row reads `0 commits behind` with nothing to act on |
