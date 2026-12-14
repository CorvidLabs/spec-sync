// A change never deletes a canonical requirement that no approved `## REMOVED` delta names
// (#1081, REQ-change-169, CHANGE-17).
//
// In CorvidLabs/starling a setup script truncated `requirements.md` before appending a change's
// one new block, and every gate passed: an approval binds only the blocks its delta names, and the
// strict check compares specs with code, not canonical requirements with their history. Here the
// branch's requirement ids are compared with those at a reference commit (the merge-base of HEAD
// and the default branch, or the change's `base_commit` when there is no default branch), and an
// id that is gone from every requirements file and that no approved REMOVED item of a change on
// the branch names is refused, by name.

/// The default branch this check compares with ("the default branch (`origin/HEAD`, else
/// `origin/main` or `origin/master`)"): `origin/HEAD` only when it resolves to a commit and is not
/// the remote-tracking ref of the branch HEAD is on, else the first of `origin/main` and
/// `origin/master` that is usable the same way. An `origin/HEAD` left dangling, by a default
/// branch renamed and then pruned, names no default branch; nor does one a clone of a single
/// branch (`git clone --branch <b>`) points at `origin/<b>`, since comparing a branch with its own
/// pushed tip finds nothing lost (corvid-agent on #1108). It is local to this check, so the other
/// callers of `remote_default_ref` do not change. Its Git queries keep the argument shapes the
/// rest of SpecSync asks, which `git_utils` knows read nothing but facts: a `symbolic-ref` with
/// one more option counts as a possible write and drops every memoized repository fact.
fn lost_requirements_default_ref(root: &Path) -> Option<String> {
    // The inline path (every lifecycle command and the non-strict check) stays sequential:
    // its queries run on the calling thread, where `git_utils` memoises them, so a command
    // that asks more than once pays one set of spawns, and the short-circuit below never
    // probes `origin/main`/`origin/master` when `origin/HEAD` already answers. The concurrent
    // speculative fetch (`default_branch_facts`) exists only for the strict check's warm
    // handle, whose result is joined once; running it here would double the spawns this
    // command is allowed (`change::lifecycle_commands_stay_within_git_spawn_ceilings`).
    let own = git_output(root, &["symbolic-ref", "--short", "HEAD"])
        .map(|branch| format!("origin/{branch}"));
    let usable = |candidate: &str| {
        let commit = format!("{candidate}^{{commit}}");
        own.as_deref() != Some(candidate)
            && git_output(root, &["rev-parse", "--verify", commit.as_str()]).is_some()
    };
    git_output(root, &["symbolic-ref", "--short", "refs/remotes/origin/HEAD"])
        .filter(|candidate| usable(candidate))
        .or_else(|| {
            ["origin/main", "origin/master"]
                .into_iter()
                .find(|candidate| usable(candidate))
                .map(str::to_string)
        })
}

/// The four independent default-branch facts. Every fact costs one Git process spawn, and on
/// a loaded host a spawn is the dominant cost of the whole check; the facts are the same
/// read-only shapes the sequential version asked, memoized by `git_utils` as usual, so they
/// are fetched concurrently and the decision runs over the joined results. Fetching is kept
/// separate from deciding so a caller that already has other git work in flight (the project
/// check's repository guard) can run both beside each other.
struct DefaultBranchFacts {
    own_branch: Option<String>,
    head_candidate: Option<String>,
    main_commit: Option<String>,
    master_commit: Option<String>,
}

fn default_branch_facts(root: &Path) -> DefaultBranchFacts {
    std::thread::scope(|scope| {
        let own = scope.spawn(|| git_output(root, &["symbolic-ref", "--short", "HEAD"]));
        let head = scope.spawn(|| {
            git_output(root, &["symbolic-ref", "--short", "refs/remotes/origin/HEAD"])
        });
        let main = scope.spawn(|| git_output(root, &["rev-parse", "--verify", "origin/main^{commit}"]));
        let master = scope.spawn(|| {
            git_output(root, &["rev-parse", "--verify", "origin/master^{commit}"])
        });
        DefaultBranchFacts {
            own_branch: join_fact(own),
            head_candidate: join_fact(head),
            main_commit: join_fact(main),
            master_commit: join_fact(master),
        }
    })
}

fn default_branch_from_facts(root: &Path, facts: &DefaultBranchFacts) -> Option<String> {
    let DefaultBranchFacts {
        own_branch,
        head_candidate,
        main_commit,
        master_commit,
    } = facts;
    let own = own_branch.as_ref().map(|branch| format!("origin/{branch}"));
    // `usable` with the commit already fetched: same decision, no spawn.
    let usable_with = |candidate: &str, commit: &Option<String>| {
        own.as_deref() != Some(candidate) && commit.is_some()
    };
    // `usable` fetching the commit itself: for a candidate the speculation did not cover.
    let usable_live = |candidate: &str| {
        if own.as_deref() == Some(candidate) {
            return false;
        }
        let commit = format!("{candidate}^{{commit}}");
        git_output(root, &["rev-parse", "--verify", commit.as_str()]).is_some()
    };
    if let Some(candidate) = head_candidate {
        let ok = match candidate.as_str() {
            "origin/main" => usable_with(candidate, main_commit),
            "origin/master" => usable_with(candidate, master_commit),
            _ => usable_live(candidate),
        };
        if ok {
            return Some(candidate.clone());
        }
    }
    [
        ("origin/main", main_commit),
        ("origin/master", master_commit),
    ]
    .into_iter()
    .find(|(candidate, commit)| usable_with(candidate, commit))
    .map(|(candidate, _)| candidate.to_string())
}

/// Join a scoped fact thread, re-raising a panic in it exactly as the sequential version's
/// would have propagated: a lost Git fact is never silently downgraded to "unavailable".
fn join_fact<T>(handle: std::thread::ScopedJoinHandle<T>) -> T {
    handle.join().unwrap_or_else(|payload| std::panic::panic_any(payload))
}

/// Where the branch's requirements are compared from, or `None` when there is nothing to compare
/// with: no default branch, and no `base_commit` in HEAD's history. `Err` when a default branch
/// exists and Git cannot give its merge-base with HEAD (fail closed, as REQ-change-142).
fn lost_requirements_reference(
    root: &Path,
    base_commit: Option<&str>,
    facts: Option<&DefaultBranchFacts>,
) -> Result<Option<String>, String> {
    // The inline path (no warm facts) decides sequentially through
    // `lost_requirements_default_ref` on the calling thread: `git_utils` memoises its queries,
    // repeated asks in one command pay one set of spawns, and `origin/main`/`origin/master`
    // are never probed when `origin/HEAD` answers. The concurrent speculative fetch stays on
    // the strict check's warm handle, whose result is joined once.
    let default = match facts {
        Some(facts) => default_branch_from_facts(root, facts),
        None => lost_requirements_default_ref(root),
    };
    if let Some(default) = default {
        return git_output_allow_empty(root, &["merge-base", "HEAD", default.as_str()])
            .map(|text| text.trim().to_string())
            .filter(|commit| is_canonical_commit_id(commit))
            .map(Some)
            .ok_or_else(|| format!("Git cannot read the merge-base of HEAD and {default}"));
    }
    Ok(base_commit
        .filter(|base| is_canonical_commit_id(base))
        .filter(|base| commit_is_ancestor(root, base, "HEAD") == Some(true))
        .map(str::to_string))
}

/// Whether `path` (project-relative) is a requirements file: `requirements.md`, or a legacy
/// `<module>.req.md`, as `hash_cache.rs` and the merge driver already read them.
fn is_requirements_file(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name == "requirements.md" || name.ends_with(".req.md")
}

/// The names in a NUL-separated Git listing (`-z`), which Git never quotes; a plain listing
/// C-quotes a non-ASCII path under the default `core.quotePath` (Codex on #1108).
fn nul_separated(listing: &str) -> impl Iterator<Item = &str> {
    listing.split('\0').filter(|name| !name.is_empty())
}

/// Read bounded Git output without altering its path or blob bytes.
fn git_raw_utf8(root: &Path, args: &[&str]) -> Option<String> {
    let output = run_git_bounded(root, args, None, MAX_GIT_COMMAND_OUTPUT_BYTES).ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout).ok()
}

/// Git terminates its prefix with a newline. A space can be part of the directory name.
fn requirement_repo_prefix(root: &Path) -> Result<String, String> {
    let mut prefix = git_raw_utf8(root, &["rev-parse", "--show-prefix"])
        .ok_or_else(|| "unable to determine project path within Git repository".to_string())?;
    if prefix.ends_with('\n') {
        prefix.pop();
    }
    Ok(prefix)
}

/// Where canonical requirements files live ("under the specs directory or beside a registered
/// spec"). `directories`, the specs directories, are read to any depth. `companions`, the
/// directories of the registered specs, are read without descending, each for its own
/// `requirements.md` and `<module>.req.md`; the project root is `""` (Codex on #1108, both
/// rounds; ss-lead's guard). A companion inside a specs directory adds nothing.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct RequirementScope {
    directories: Vec<String>,
    companions: Vec<String>,
}

impl RequirementScope {
    /// Adds the specs directory `directory`. One that leaves the project adds nothing, so Git is
    /// never handed a pathspec outside the repository; `specsync check` names that configuration
    /// itself (the tester's run on #1108 at 4ced5a26).
    fn add_directory(&mut self, directory: &str) {
        let directory = directory.trim_end_matches('/');
        if !matches!(directory, "" | ".") && normalize_project_path(directory).is_err() {
            return;
        }
        if !self.directories.iter().any(|known| known == directory) {
            self.directories.push(directory.to_string());
        }
    }

    /// Adds the directory of each spec `registry` maps. A path that leaves the project adds
    /// nothing, as `canonical_module_paths` refuses it (Codex's second round). The working tree's
    /// registry is judged on disk (`safe_project_path`); one read at a reference is judged as the
    /// path it was there, not by today's tree (Codex's fourth round).
    fn add_registry(&mut self, root: &Path, registry: &crate::types::RegistryEntry, on_disk: bool) {
        for (_, path) in &registry.specs {
            let Ok(path) = normalize_project_path(path) else {
                continue;
            };
            if on_disk && safe_project_path(root, &path).is_err() {
                continue;
            }
            let directory = path
                .rsplit_once('/')
                .map_or("", |(directory, _)| directory)
                .trim_end_matches('/');
            if !self.companions.iter().any(|known| known == directory) {
                self.companions.push(directory.to_string());
            }
        }
    }

    /// Adds every directory and companion directory of `other`.
    fn extend(&mut self, other: &RequirementScope) {
        for directory in &other.directories {
            self.add_directory(directory);
        }
        for companion in &other.companions {
            if !self.companions.contains(companion) {
                self.companions.push(companion.clone());
            }
        }
    }

    /// The companion directories that no specs directory already covers.
    fn own_companions(&self) -> impl Iterator<Item = &str> {
        self.companions.iter().map(String::as_str).filter(|companion| {
            !self.directories.iter().any(|directory| {
                directory == "."
                    || *companion == directory.as_str()
                    || companion.starts_with(&format!("{directory}/"))
            })
        })
    }

    /// The Git pathspecs naming the same files, relative to the project root.
    fn pathspecs(&self) -> Vec<String> {
        let mut pathspecs: Vec<String> = self
            .directories
            .iter()
            .map(|directory| format!(":(literal){directory}"))
            .collect();
        for companion in self.own_companions() {
            let (literal, glob) = if companion.is_empty() {
                (String::new(), String::new())
            } else {
                (format!("{companion}/"), format!("{}/", glob_escaped(companion)))
            };
            pathspecs.push(format!(":(literal){literal}requirements.md"));
            pathspecs.push(format!(":(glob){glob}*.req.md"));
        }
        pathspecs
    }
}

/// `text` with every character a `:(glob)` pathspec reads as a wildcard escaped.
fn glob_escaped(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        if matches!(character, '*' | '?' | '[' | ']' | '\\') {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}

/// The scope the working tree's configuration and registry give.
fn requirement_scope(root: &Path) -> RequirementScope {
    let mut scope = RequirementScope::default();
    scope.add_directory(&crate::config::load_config(root).specs_dir);
    if let Ok(Some(registry)) = crate::registry::load_local_registry(root) {
        scope.add_registry(root, &registry, true);
    }
    scope
}

/// The registry files `load_local_registry` reads, in the order it tries them.
const REGISTRY_PATH_CANDIDATES: [&str; 2] = [".specsync/registry.toml", "specsync-registry.toml"];

/// Adds to `scope` what was canonical at `reference` ("in such a file at the reference commit";
/// Codex on #1108): the specs directory its configuration named and the specs its registry held,
/// read through Git in the order the loaders read them on disk. Returns the directory names the
/// reference excluded, by which a file canonical then is judged, so a directory the branch newly
/// excludes still counts there (Codex's second round). With no configuration file there, the
/// defaults apply; one that does not parse adds no specs directory and excludes only Git's and
/// SpecSync's directories. A registry that is not there or does not parse adds nothing, as on
/// disk. `Err` when Git cannot read the tree or an object.
fn add_reference_requirement_scope(
    root: &Path,
    reference: &str,
    prefix: &str,
    scope: &mut RequirementScope,
) -> Result<BTreeSet<String>, String> {
    let short = &reference[..reference.len().min(12)];
    let candidates: Vec<String> = crate::config::CONFIG_PATH_CANDIDATES
        .iter()
        .chain(REGISTRY_PATH_CANDIDATES.iter())
        .map(|path| format!(":(literal){path}"))
        .collect();
    let mut args = vec!["ls-tree", "-z", "--name-only", "--end-of-options", reference, "--"];
    args.extend(candidates.iter().map(String::as_str));
    let listed = git_raw_utf8(root, &args)
        .ok_or_else(|| format!("cannot read the tree of {short}"))?;
    let present: BTreeSet<&str> = nul_separated(&listed).collect();
    let read = |path: &str| {
        let object = format!("{reference}:{prefix}{path}");
        git_raw_utf8(root, &["show", object.as_str()])
            .ok_or_else(|| format!("cannot read {path} at {short}"))
    };
    let mut excluded: BTreeSet<String> = ALWAYS_EXCLUDED_DIRECTORIES.map(String::from).into();
    let config = match crate::config::CONFIG_PATH_CANDIDATES
        .iter()
        .find(|path| present.contains(**path))
    {
        Some(&path) => crate::config::parse_config_content_checked_with_source_dirs(
            Path::new(path),
            &read(path)?,
            root,
            Some(Vec::new()),
        )
        .ok(),
        None => Some(crate::types::SpecSyncConfig::default()),
    };
    if let Some(config) = config {
        scope.add_directory(&config.specs_dir);
        excluded.extend(config.exclude_dirs);
    }
    if let Some(&path) = REGISTRY_PATH_CANDIDATES
        .iter()
        .find(|path| present.contains(**path))
    {
        let content = read(path)?;
        if let Some(registry) = reference_registry(path, &content)? {
            scope.add_registry(root, &registry, false);
        }
    }
    Ok(excluded)
}

/// The registry `content`, read at a reference commit from `path`, parsed by the loader the
/// working tree's registry goes through (`load_local_registry`), from a private copy at the same
/// relative path; `None` when it is inert or does not parse, as on disk.
fn reference_registry(
    path: &str,
    content: &str,
) -> Result<Option<crate::types::RegistryEntry>, String> {
    let unreadable = |error: std::io::Error| format!("cannot copy {path} to read it: {error}");
    let copy = tempfile::tempdir().map_err(unreadable)?;
    // The private copy is its own root, so the write stays confined to it (REQ-util-002).
    let file = copy.path().join(path);
    crate::util::write_project_file(copy.path(), &file, content.as_bytes()).map_err(unreadable)?;
    Ok(crate::registry::load_local_registry(copy.path()).ok().flatten())
}

/// How two requirement ids sort for a person: runs of digits compare as numbers, so
/// `REQ-a-2` comes before `REQ-a-10` (ss-lead's review of #1081). Equal numbers with different
/// zero padding fall back to the text, so the order is total.
fn natural_order(left: &str, right: &str) -> std::cmp::Ordering {
    fn runs(text: &str) -> Vec<(bool, &str)> {
        let mut runs = Vec::new();
        let mut start = 0;
        let mut digits = None;
        for (index, character) in text.char_indices() {
            let digit = character.is_ascii_digit();
            if digits.is_some_and(|previous| previous != digit) {
                runs.push((digits.unwrap_or(false), &text[start..index]));
                start = index;
            }
            digits = Some(digit);
        }
        if start < text.len() {
            runs.push((digits.unwrap_or(false), &text[start..]));
        }
        runs
    }
    let (left_runs, right_runs) = (runs(left), runs(right));
    for (a, b) in left_runs.iter().zip(&right_runs) {
        let order = match (a, b) {
            ((true, a), (true, b)) => {
                let (a, b) = (a.trim_start_matches('0'), b.trim_start_matches('0'));
                a.len().cmp(&b.len()).then_with(|| a.cmp(b))
            }
            ((_, a), (_, b)) => a.cmp(b),
        };
        if order != std::cmp::Ordering::Equal {
            return order;
        }
    }
    left_runs
        .len()
        .cmp(&right_runs.len())
        .then_with(|| left.cmp(right))
}

/// The `### REQ-` heading ids of `text`, outside fenced blocks, each with its block body
/// (everything after the heading line up to the next heading, trimmed).
fn requirement_blocks(text: &str) -> Vec<(String, String)> {
    let mut blocks: Vec<(String, String)> = Vec::new();
    let mut fence: Option<(char, usize)> = None;
    let mut current: Option<(String, Vec<&str>)> = None;
    for line in text.lines() {
        if let Some(mark) = fence_mark(line) {
            match fence {
                None => fence = Some((mark.marker, mark.length)),
                Some((marker, length)) if mark.marker == marker && mark.length >= length && mark.bare => {
                    fence = None
                }
                _ => {}
            }
            if let Some((_, body)) = current.as_mut() {
                body.push(line);
            }
            continue;
        }
        if fence.is_none() && line.trim_start().starts_with('#') {
            if let Some((id, body)) = current.take() {
                blocks.push((id, body.join("\n").trim().to_string()));
            }
            if let Some(id) = crate::validator::requirement_heading_id(line.trim_end()) {
                current = Some((id.to_string(), Vec::new()));
            }
            continue;
        }
        if let Some((_, body)) = current.as_mut() {
            body.push(line);
        }
    }
    if let Some((id, body)) = current.take() {
        blocks.push((id, body.join("\n").trim().to_string()));
    }
    blocks
}

/// Git's directory and SpecSync's, which no configuration can make canonical.
const ALWAYS_EXCLUDED_DIRECTORIES: [&str; 2] = [".git", ".specsync"];

/// The directory names the check never reads requirements from, wherever they sit: Git's own
/// directory, SpecSync's (whose change workspaces and archives hold `requirements.md` artifacts,
/// not canonical requirements), and the project's `exclude_dirs` (ss-lead's review of #1081).
fn excluded_requirement_directories(root: &Path) -> BTreeSet<String> {
    let mut excluded: BTreeSet<String> = ALWAYS_EXCLUDED_DIRECTORIES.map(String::from).into();
    excluded.extend(crate::config::load_config(root).exclude_dirs);
    excluded
}

/// Whether the project-relative `path` lies under none of the `excluded` directory names.
fn is_scanned_requirements_path(path: &str, excluded: &BTreeSet<String>) -> bool {
    let mut components: Vec<&str> = path.split('/').collect();
    components.pop();
    components.iter().all(|component| !excluded.contains(*component))
}

/// Resolve file links against project-relative paths in the selected snapshot. Directory
/// links and a parent step after a named component need directory traversal and are
/// unsupported here. The inspector supplies each file's type and any link payload.
fn requirement_file_chain(
    path: &str,
    excluded: &BTreeSet<String>,
    mut inspect: impl FnMut(&str) -> Result<Option<String>, String>,
) -> Result<Vec<String>, String> {
    let mut chain = vec![path.to_string()];
    loop {
        let current = chain.last().unwrap();
        let Some(target) = inspect(current)? else {
            return Ok(chain);
        };
        validate_portable_symlink_target(&target)?;
        let mut components: Vec<&str> = current.split('/').collect();
        components.pop();
        let mut named = false;
        for component in target.split('/') {
            match component {
                "" | "." => {}
                ".." => {
                    if named {
                        return Err("parent step after a named link target component".into());
                    }
                    components.pop().ok_or("symbolic link target leaves the project")?;
                }
                name => {
                    named = true;
                    components.push(name);
                }
            }
        }
        if !named || target.ends_with('/') || target.ends_with("/.") {
            return Err("symbolic link target must name a file".into());
        }
        let next = components.join("/");
        if !is_scanned_requirements_path(&next, excluded) {
            return Err("symbolic link target enters an excluded directory".into());
        }
        if chain.len() > 16 || chain.contains(&next) {
            return Err("symbolic link is cyclic or exceeds 16 hops".into());
        }
        chain.push(next);
    }
}

/// The mode of each candidate in this exact committed snapshot, including file symlinks.
fn reference_requirement_modes(
    root: &Path,
    reference: &str,
    scope: &RequirementScope,
    excluded: &BTreeSet<String>,
) -> Option<BTreeMap<String, u32>> {
    let mut modes = BTreeMap::new();
    let mut insert = |listing: &str| {
        for entry in nul_separated(listing) {
            let (metadata, path) = entry.split_once('\t')?;
            if is_requirements_file(path) && is_scanned_requirements_path(path, excluded) {
                let mode = u32::from_str_radix(metadata.split_whitespace().next()?, 8).ok()?;
                // A directory can appear in a nonrecursive companion listing.
                if mode != 0o040000 {
                    modes.insert(path.to_string(), mode);
                }
            }
        }
        Some(())
    };
    if !scope.directories.is_empty() {
        let pathspecs: Vec<_> = scope.directories.iter().map(|path| format!(":(literal){path}")).collect();
        let mut args = vec!["ls-tree", "-r", "-z", "--end-of-options", reference, "--"];
        args.extend(pathspecs.iter().map(String::as_str));
        insert(&git_raw_utf8(root, &args)?)?;
    }
    // Git's tree reader takes no glob. List only the registered companion directory itself.
    for companion in scope.own_companions() {
        let directory = format!(":(literal){companion}/");
        let mut args = vec!["ls-tree", "-z", "--end-of-options", reference];
        if !companion.is_empty() {
            args.extend(["--", directory.as_str()]);
        }
        insert(&git_raw_utf8(root, &args)?)?;
    }
    Some(modes)
}

fn historical_requirement_content(
    root: &Path,
    reference: &str,
    prefix: &str,
    path: &str,
    mode: u32,
    excluded: &BTreeSet<String>,
) -> Result<(String, String), String> {
    let read_blob = |file: &str| {
        let object = format!("{reference}:{prefix}{file}");
        let output = run_git_bounded(
            root,
            &["show", object.as_str()],
            None,
            crate::util::MAX_SPEC_FILE_BYTES as usize,
        )?;
        if !output.status.success() {
            return Err(format!("Git cannot read {file}"));
        }
        String::from_utf8(output.stdout).map_err(|error| error.to_string())
    };
    let chain = requirement_file_chain(path, excluded, |file| {
        let mode = if file == path {
            mode
        } else {
            let literal = format!(":(literal){file}");
            let listing = git_raw_utf8(
                root, &["ls-tree", "-z", "--end-of-options", reference, "--", &literal],
            ).ok_or_else(|| format!("Git cannot inspect symbolic link target {file}"))?;
            nul_separated(&listing)
                .filter_map(|entry| entry.split_once('\t'))
                .find(|(_, listed)| *listed == file)
                .and_then(|(metadata, _)| metadata.split_whitespace().next())
                .and_then(|mode| u32::from_str_radix(mode, 8).ok())
                .ok_or_else(|| format!("symbolic link target {file} is missing or uses a directory link"))?
        };
        match mode {
            0o100644 | 0o100755 => Ok(None),
            0o120000 => read_blob(file).map(Some),
            _ => Err(format!("{file} does not name a regular file")),
        }
    })?;
    let resolved = chain.into_iter().last().unwrap();
    let text = read_blob(&resolved)?;
    Ok((resolved, text))
}

/// How the working-tree scan treats a scope directory.
enum ScopeDirectory {
    Read,
    Skip,
    /// Its path or metadata could not be read, with the error (REQ-change-177).
    Unreadable(String),
}

/// Whether the scope directory `directory` is read: a directory that leads outside the project, or
/// is itself a link, is not read (Codex on #1108, third round), nor one that does not exist. The
/// project root always is. One whose path or metadata cannot be read for another reason is named,
/// so what it holds is never read as lost (Codex and corvid-agent on #1134).
fn scope_directory(root: &Path, directory: &str) -> ScopeDirectory {
    if directory.is_empty() || directory == "." {
        return ScopeDirectory::Read;
    }
    let path = match safe_project_path(root, directory) {
        Ok(path) => path,
        Err(error) if error.starts_with("failed to resolve") => {
            return ScopeDirectory::Unreadable(format!("{directory}: {error}"));
        }
        Err(_) => return ScopeDirectory::Skip,
    };
    match fs::symlink_metadata(path) {
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
            ) =>
        {
            ScopeDirectory::Skip
        }
        Err(error) => ScopeDirectory::Unreadable(format!("{directory}: {error}")),
        Ok(metadata) if metadata.file_type().is_symlink() => ScopeDirectory::Skip,
        Ok(_) => ScopeDirectory::Read,
    }
}

/// One entry of a directory listing, as the working-tree scan reads it: its path and kind, or the
/// path and the error that kept it from being read, whether the listing yielded the error or the
/// entry's kind could not be read (Codex on #1134, second round; REQ-change-177).
fn listed_entry(
    directory: &Path,
    entry: std::io::Result<(PathBuf, std::io::Result<fs::FileType>)>,
) -> Result<(PathBuf, fs::FileType), (PathBuf, std::io::Error)> {
    match entry {
        Err(error) => Err((directory.to_path_buf(), error)),
        Ok((path, Err(error))) => Err((path, error)),
        Ok((path, Ok(kind))) => Ok((path, kind)),
    }
}

/// What the working-tree scan found: each readable requirements file with its blocks, and errors
/// that leave the contents of tracked requirements files uncertain (REQ-change-177).
struct WorkingRequirements {
    files: Vec<WorkingRequirementFile>,
    unreadable: Vec<WorkingRequirementReadError>,
}

enum WorkingRequirementReadError {
    Listing { path: String, message: String },
    File { chain: Vec<String>, message: String },
}

struct WorkingRequirementFile {
    chain: Vec<String>,
    blocks: Vec<(String, String)>,
}

/// Every requirements file on disk in `scope`, with the paths needed to keep its content
/// tracked. Walk directories without following links, and resolve canonical file links.
/// Report an unreadable tracked file or directory before treating its contents as lost.
fn working_tree_requirement_blocks(
    root: &Path,
    scope: &RequirementScope,
    excluded: &BTreeSet<String>,
) -> WorkingRequirements {
    let mut unreadable = Vec::new();
    let git_path = |path: &Path| {
        let relative = path.strip_prefix(root).unwrap_or(path).to_string_lossy();
        if cfg!(windows) {
            relative.replace('\\', "/")
        } else {
            relative.into_owned()
        }
    };
    let note_listing_error = |unreadable: &mut Vec<WorkingRequirementReadError>, path: &Path, error: std::io::Error| {
        if error.kind() != std::io::ErrorKind::NotFound {
            let relative = git_path(path);
            let message = format!("{relative}: {error}");
            unreadable.push(WorkingRequirementReadError::Listing { path: relative, message });
        }
    };
    let mut files = Vec::new();
    let mut pending: Vec<PathBuf> = Vec::new();
    for directory in &scope.directories {
        match scope_directory(root, directory) {
            ScopeDirectory::Read => pending.push(root.join(directory)),
            ScopeDirectory::Skip => {}
            ScopeDirectory::Unreadable(what) => {
                unreadable.push(WorkingRequirementReadError::Listing { path: directory.clone(), message: what });
            }
        }
    }
    while let Some(directory) = pending.pop() {
        let entries = match crate::util::read_project_dir_entries(root, &directory) {
            Ok(entries) => entries,
            Err(error) => {
                note_listing_error(&mut unreadable, &directory, error);
                continue;
            }
        };
        for entry in entries {
            let entry = entry.map(|entry| (entry.path(), entry.file_type()));
            let (path, kind) = match listed_entry(&directory, entry) {
                Ok(listed) => listed,
                Err((path, error)) => {
                    note_listing_error(&mut unreadable, &path, error);
                    continue;
                }
            };
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            if kind.is_dir() {
                if !excluded.contains(name.as_ref()) {
                    pending.push(path);
                }
            } else if (kind.is_file() || kind.is_symlink()) && is_requirements_file(&name) {
                files.push(path);
            }
        }
    }
    for companion in scope.own_companions() {
        match scope_directory(root, companion) {
            ScopeDirectory::Read => {}
            ScopeDirectory::Skip => continue,
            ScopeDirectory::Unreadable(what) => {
                unreadable.push(WorkingRequirementReadError::Listing { path: companion.to_string(), message: what });
                continue;
            }
        }
        let directory = root.join(companion);
        let entries = match crate::util::read_project_dir_entries(root, &directory) {
            Ok(entries) => entries,
            Err(error) => {
                note_listing_error(&mut unreadable, &directory, error);
                continue;
            }
        };
        for entry in entries {
            let entry = entry.map(|entry| (entry.path(), entry.file_type()));
            match listed_entry(&directory, entry) {
                Ok((path, kind)) => {
                    if (kind.is_file() || kind.is_symlink())
                        && is_requirements_file(&path.file_name().unwrap_or_default().to_string_lossy())
                    {
                        files.push(path);
                    }
                }
                Err((path, error)) => note_listing_error(&mut unreadable, &path, error),
            }
        }
    }
    files.sort();
    files.dedup();
    let files = files
        .into_iter()
        .filter_map(|path| {
            let relative = git_path(&path);
            if !is_scanned_requirements_path(&relative, excluded) {
                return None;
            }
            let mut read_failure = None;
            let mut inspected = Vec::new();
            let chain = requirement_file_chain(&relative, excluded, |file| {
                inspected.push(file.to_string());
                let path = root.join(file);
                let parent = path.parent().ok_or("requirements path has no parent")?;
                if let Err(error) = reject_symlink_components_for(root, parent, "requirements directory") {
                    read_failure = Some(format!("{file}: {error}"));
                    return Err(error);
                }
                let inspect = || -> std::io::Result<Option<PathBuf>> {
                    let kind = fs::symlink_metadata(&path)?.file_type();
                    if kind.is_symlink() {
                        // Read the link's pathname without following it.
                        return fs::read_link(&path).map(Some);
                    }
                    if kind.is_file() {
                        return Ok(None);
                    }
                    Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        "requirements path is not a file",
                    ))
                };
                match inspect() {
                    Ok(target) => target
                        .map(|target| target.into_os_string().into_string().map_err(|_| "symbolic link target is not UTF-8".to_string()))
                        .transpose(),
                    Err(error) => {
                        if !matches!(error.kind(), std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory)
                        {
                            read_failure = Some(format!("{file}: {error}"));
                        }
                        Err(error.to_string())
                    }
                }
            });
            let chain = match chain {
                Ok(chain) => chain,
                Err(_) => {
                    if let Some(message) = read_failure {
                        unreadable.push(WorkingRequirementReadError::File { chain: inspected, message });
                    }
                    return None;
                }
            };
            let resolved = chain.last()?;
            match crate::util::read_project_string(root, &root.join(resolved), crate::util::MAX_SPEC_FILE_BYTES) {
                Ok(text) => Some(WorkingRequirementFile { chain, blocks: requirement_blocks(&text) }),
                Err(error) => {
                    if error.kind() != std::io::ErrorKind::NotFound {
                        let message = format!("{resolved}: {error}");
                        unreadable.push(WorkingRequirementReadError::File { chain, message });
                    }
                    None
                }
            }
        })
        .collect();
    WorkingRequirements { files, unreadable }
}

/// A lifecycle commit owns its selected workspace. A sibling authorizes a removal only
/// when Git's index already contains the definition and delta that authorize it.
fn sibling_removal_is_staged(
    root: &Path,
    change: &ChangeRecord,
    approval: &ApprovalRecord,
    delta: &Path,
) -> Result<bool, String> {
    let package = strict_portable_project_path(root, &find_change_dir(root, &change.id)?)?;
    let corrections = format!("{package}/{CORRECTIONS_FILE}");
    let mut paths = BTreeSet::from([
        format!("{package}/state.json"),
        format!("{package}/approvals.json"),
        strict_portable_project_path(root, delta)?,
        corrections.clone(),
    ]);
    // Legacy definition approvals bind the selected artifacts as well as the scope.
    if change.workflow_version < 2 || approval.approved_scope.is_none() {
        let ledger = load_correction_ledger(root, change)?;
        let definition = definition_artifact_snapshot(root, change, &ledger.corrections)?;
        // Approval digests keep logical change paths when a package moves to the archive.
        let original = format!("{CHANGES_PATH}/{}/", change.id);
        for (path, _, _, _) in definition.entries {
            let indexed = match path.strip_prefix(&original) {
                Some(relative) => format!("{package}/{relative}"),
                None => path,
            };
            paths.insert(indexed);
        }
    }
    let staged = inspect_git_candidates(root, &paths, true, true)?;
    let mut compare_bytes = BTreeSet::new();
    for (path, entry) in &staged.entries {
        if entry.object_identity
            || (path == &corrections
                && entry.kind == AcceptanceInputKind::Missing
                && entry.object.is_none())
        {
            continue;
        }
        if entry.kind != AcceptanceInputKind::File
            || !matches!(entry.mode, 0o100644 | 0o100755)
            || staged.modes.get(path) != Some(&entry.mode)
            || entry.object.is_none()
        {
            return Ok(false);
        }
        compare_bytes.insert(path.clone());
    }

    // A write followed by restoring the original bytes may leave Git's stat data stale.
    let _live = crate::git_utils::live_repository_reads();
    let lfs_paths = validate_canonical_git_attributes(root, &compare_bytes)?;
    for path in compare_bytes {
        let entry = &staged.entries[&path];
        let object = entry.object.as_deref().expect("tracked index object");
        let blob = git_blob_bytes(root, object)?;
        if blob != entry.payload || (lfs_paths.contains(&path) && !is_git_lfs_pointer(&blob)) {
            return Ok(false);
        }
        if blob.is_empty() {
            // An intent-to-add entry also reports the empty blob, which is not staged evidence.
            let args = literal_candidate_git_args(
                &git_repo_prefix(root)?,
                &["diff-files", "--diff-filter=A", "--name-only", "-z"],
                &[&path],
            );
            if !run_git_required(root, &borrowed_git_args(&args), None, MAX_GIT_COMMAND_OUTPUT_BYTES)?
                .is_empty()
            {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// Adds to `removed` the requirement ids the approved `## REMOVED` items of `change` name: the
/// items of each delta its valid definition approval binds by digest. An approval that records
/// no delta digests, as one made before they existed, binds no wording, so its change adds
/// nothing until it is approved again (Codex on #1108, third round). A change whose approval or
/// delta cannot be read adds nothing either.
fn add_approved_removals(
    root: &Path,
    change: &ChangeRecord,
    is_sibling: bool,
    removed: &mut BTreeSet<String>,
) {
    let Ok(ledger) = load_approvals(root, change) else {
        return;
    };
    let Ok(approval) = effective_definition_approval(root, change, &ledger) else {
        return;
    };
    for module in &change.affected_specs {
        let Ok(path) = delta_path_checked(root, change, module) else {
            continue;
        };
        let Ok(delta) = read_bounded_change_text(root, &path, "semantic delta") else {
            continue;
        };
        let approved = approval
            .approved_delta_digests
            .as_ref()
            .is_some_and(|digests| digests.get(module) == Some(&delta_body_digest(module, &delta)));
        if !approved {
            continue;
        }
        let removals: Vec<_> = parse_delta(&delta)
            .unwrap_or_default()
            .into_iter()
            .filter(|item| {
                item.operation == DeltaOperation::Removed && item.target == DeltaTarget::Requirement
            })
            .map(|item| item.key)
            .collect();
        if removals.is_empty() {
            continue;
        }
        if is_sibling && sibling_removal_is_staged(root, change, approval, &path) != Ok(true) {
            continue;
        }
        removed.extend(removals);
    }
}

/// The requirement ids approved `## REMOVED` items name, in the deltas of every change on the
/// branch that may account for a loss: each active change past its draft, and each change the
/// branch archived after `reference`. Only the selected workspace can supply untracked removal
/// authority. A retired change accounts for nothing, in the active roster or in the archive, and neither does a delta file under the
/// archive path with no archived record around it (Codex on #1108; one mechanism for both).
fn removed_requirement_ids_on_branch(
    root: &Path,
    reference: &str,
    selected_id: Option<&str>,
) -> Result<BTreeSet<String>, String> {
    let mut removed = BTreeSet::new();
    // A change that cannot be read accounts for no removal, and never turns this refusal into its
    // own error (ss-lead's review of #1081, #1104's pattern); so is every change when the changes
    // directory itself cannot be read. Either way the lost ids are still named.
    let readable = list_changes(root).map(|roster| roster.records).unwrap_or_default();
    for change in readable.iter().filter(|change| {
        matches!(
            change.state,
            ChangeState::Approved
                | ChangeState::Implementing
                | ChangeState::Verifying
                | ChangeState::Accepted
        )
    }) {
        add_approved_removals(root, change, Some(change.id.as_str()) != selected_id, &mut removed);
    }
    let archive = format!(":(literal){ARCHIVE_PATH}");
    let added = git_raw_utf8(
        root,
        &[
            "diff",
            "--relative",
            "--name-only",
            "-z",
            "--no-renames",
            "--diff-filter=A",
            reference,
            "--",
            archive.as_str(),
        ],
    )
    .ok_or_else(|| "cannot read the changes this branch archived".to_string())?;
    // `change finalize` moves a change into the archive before its tip is committed, and Git's diff
    // does not list a file it does not track yet (corvid-agent on #1108).
    let untracked = git_raw_utf8(
        root,
        &["ls-files", "-z", "--others", "--exclude-standard", "--", archive.as_str()],
    )
    .ok_or_else(|| "cannot read the changes this branch archived".to_string())?;
    for path in nul_separated(&added).chain(nul_separated(&untracked)) {
        // The archived record of a change: `<archive>/<package>/state.json`, one level down.
        let Some(package) = path
            .strip_prefix(ARCHIVE_PATH)
            .and_then(|rest| rest.strip_prefix('/'))
            .and_then(|rest| rest.strip_suffix("/state.json"))
            .filter(|package| !package.is_empty() && !package.contains('/'))
        else {
            continue;
        };
        let directory = root.join(ARCHIVE_PATH).join(package);
        let Ok(change) = crate::util::read_project_bytes(
            root,
            &directory.join("state.json"),
            crate::util::MAX_STATE_FILE_BYTES,
        )
            .map_err(|error| error.to_string())
            .and_then(|bytes| {
                serde_json::from_slice::<ChangeRecord>(&bytes).map_err(|error| error.to_string())
            })
        else {
            continue;
        };
        // Only an archived change, and only the package SpecSync resolves its id to, so that its
        // approval and deltas are read from this record.
        let resolved = find_change_dir(root, &change.id)
            .ok()
            .and_then(|found| fs::canonicalize(found).ok());
        let Ok(here) = fs::canonicalize(&directory) else {
            continue;
        };
        if change.state != ChangeState::Archived || resolved.as_ref() != Some(&here) {
            continue;
        }
        // Archived after the reference: a package the reference already held, renamed since,
        // authorizes nothing new (Codex on #1108, fourth round).
        if archived_at(root, reference, &change.id)? {
            continue;
        }
        add_approved_removals(root, &change, Some(change.id.as_str()) != selected_id, &mut removed);
    }
    Ok(removed)
}

/// Whether `commit`'s tree already holds an archive package for change `id`: a directory named as
/// `change finalize` names it (`<date>-<id>`, or `<id>`) whose `state.json` there names `id`.
fn archived_at(root: &Path, commit: &str, id: &str) -> Result<bool, String> {
    let archive = format!(":(literal){ARCHIVE_PATH}/");
    let listed = git_raw_utf8(
        root,
        &["ls-tree", "-z", "--name-only", "--end-of-options", commit, "--", archive.as_str()],
    )
    .ok_or_else(|| "cannot read the changes this branch archived".to_string())?;
    let prefix = requirement_repo_prefix(root).map_err(|error| format!("cannot read Git: {error}"))?;
    let suffix = format!("-{id}");
    for package in nul_separated(&listed) {
        let name = package.rsplit('/').next().unwrap_or(package);
        if name != id && !name.ends_with(&suffix) {
            continue;
        }
        let object = format!("{commit}:{prefix}{package}/state.json");
        let named = git_raw_utf8(root, &["show", object.as_str()])
            .and_then(|text| serde_json::from_str::<ChangeRecord>(&text).ok())
            .is_some_and(|record| record.id == id);
        if named {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The way out of a refusal that could not read Git (Leif's rule 3): repair the repository or
/// fetch the default branch, unshallowing a shallow clone, then check again.
fn lost_requirements_way_out(root: &Path, retry: &str) -> String {
    let shallow = git_output_allow_empty(root, &["rev-parse", "--is-shallow-repository"])
        .is_some_and(|text| text.trim() == "true");
    let fetch = if shallow {
        "`git fetch --unshallow origin`"
    } else {
        "`git fetch origin`"
    };
    format!("repair the repository or fetch the default branch ({fetch}), then run `{retry}` again")
}

/// REQ-change-169: refuse a change on a branch that lost a canonical requirement that no approved
/// `## REMOVED` delta names. `Ok(None)` when nothing is lost or every loss is accounted for;
/// `Ok(Some(note))` when there is nothing to compare with; `Err` with the refusal otherwise.
fn ensure_no_lost_requirements(root: &Path, record: &ChangeRecord) -> Result<Option<String>, String> {
    let retry = format!("specsync change check {}", shell_word(&record.id));
    requirement_loss_result(root, Some(record), &retry, None)
}

/// Compare a managed Git branch with its default reference even without a change record.
/// Policy ownership and presentation stay with each caller.
pub(crate) fn project_lost_requirements(root: &Path, retry: &str) -> Result<Option<String>, String> {
    // The repository guard and the default-branch facts are independent read-only Git
    // queries, so both are fetched in one scope: outside a repository the guard's `Ok(None)`
    // decides exactly as the sequential version's did, and inside one the guard's spawn no
    // longer sits serially ahead of the fact spawns (one spawn's wall time saved).
    let (is_repo, facts) = std::thread::scope(|scope| {
        let repo = scope.spawn(|| crate::git_utils::is_git_repo(root));
        let facts = default_branch_facts(root);
        (join_fact(repo), facts)
    });
    if !is_repo {
        return Ok(None);
    }
    requirement_loss_result(root, None, retry, Some(&facts))
}

/// Lost-req Git facts pre-spawned at command start and joined at the original consumption
/// point. The repository guard and the four default-branch facts need nothing from discovery,
/// classification, or configuration — only the root — so they overlap the phases before the
/// lost-req comparison instead of sitting serially in front of it.
pub(crate) struct LostRequirementsWarm {
    handle: Option<std::thread::JoinHandle<LostReqFacts>>,
}

/// The joined result of the guard + facts fetch.
struct LostReqFacts {
    is_repo: bool,
    facts: DefaultBranchFacts,
}

fn fetch_lost_req_facts(root: &Path) -> LostReqFacts {
    // The guard and the facts are independent read-only Git queries, so both are fetched in
    // one scope: outside a repository the guard's `Ok(None)` decides exactly as the sequential
    // version's did, and inside one the guard's spawn no longer sits serially ahead of the
    // fact spawns.
    let (is_repo, facts) = std::thread::scope(|scope| {
        let repo = scope.spawn(|| crate::git_utils::is_git_repo(root));
        let facts = default_branch_facts(root);
        (join_fact(repo), facts)
    });
    LostReqFacts { is_repo, facts }
}

impl LostRequirementsWarm {
    /// Spawn the fetch on a named background thread; `None` when the thread cannot start —
    /// the consumer then fetches inline exactly as before.
    pub(crate) fn spawn(root: &Path) -> Option<Self> {
        let warm_root = root.to_path_buf();
        let handle = std::thread::Builder::new()
            .name("lost-req-warm".to_string())
            .spawn(move || fetch_lost_req_facts(&warm_root))
            .ok()?;
        Some(Self { handle: Some(handle) })
    }

    /// Join the pre-spawned fetch; a thread that panicked (or is absent) re-fetches inline —
    /// the same facts the sequential version would have produced, and a panic inside a Git
    /// query propagates from the inline fetch exactly where the sequential version's would.
    fn take(self, root: &Path) -> LostReqFacts {
        match self.handle {
            Some(handle) => handle.join().unwrap_or_else(|_| fetch_lost_req_facts(root)),
            None => fetch_lost_req_facts(root),
        }
    }
}

/// [`project_lost_requirements`] that consumes a warm fetch pre-spawned at command start.
/// The decision is identical: the joined guard decides `Ok(None)`, and the joined facts feed
/// the comparison.
pub(crate) fn project_lost_requirements_warm(
    root: &Path,
    retry: &str,
    warm: LostRequirementsWarm,
) -> Result<Option<String>, String> {
    let fetched = warm.take(root);
    if !fetched.is_repo {
        return Ok(None);
    }
    requirement_loss_result(root, None, retry, Some(&fetched.facts))
}

fn requirement_loss_result(
    root: &Path,
    record: Option<&ChangeRecord>,
    retry: &str,
    facts: Option<&DefaultBranchFacts>,
) -> Result<Option<String>, String> {
    lost_requirements_check(root, record, retry, facts).map_err(|refusal| match refusal {
        LostRequirementsRefusal::Lost(message) | LostRequirementsRefusal::Misconfigured(message) => {
            message
        }
        // In a partial clone whose one download failed, the way out is that download
        // (REQ-change-172): `git fetch origin` brings no blobs to a blobless clone.
        LostRequirementsRefusal::Unreadable(what) => format!(
            "cannot tell whether this branch lost canonical requirements: {what}; {}",
            partial_clone_download_refusal(root)
                .unwrap_or_else(|| lost_requirements_way_out(root, retry))
        ),
        // A path in the working tree that could not be read may hold what reads as lost
        // (REQ-change-177, #1117): name it, and the way out is to make it readable.
        LostRequirementsRefusal::UnreadableWorkingTree(paths) => format!(
            "cannot tell whether this branch lost canonical requirements: cannot read {}; make {} readable, then run `{retry}` again",
            paths.join("; cannot read "),
            if paths.len() == 1 { "it" } else { "them" }
        ),
    })
}

/// Mutating lifecycle callers hold the project lock when recording a refusal.
fn ensure_no_lost_requirements_recording_refusal(
    root: &Path,
    record: &ChangeRecord,
) -> Result<Option<String>, String> {
    let result = ensure_no_lost_requirements(root, record);
    if let Err(error) = &result {
        record_refused_attempt(root, record, error).map_err(|write_error| {
            format!("{error}\ncould not record refused attempt ({write_error})")
        })?;
    }
    result
}

/// Why `lost_requirements_check` refuses: requirements were lost, the configuration names a
/// specs directory outside the project, Git could not be read, or a requirements path in the
/// working tree could not be read where a loss would otherwise be reported.
enum LostRequirementsRefusal {
    Lost(String),
    Misconfigured(String),
    Unreadable(String),
    UnreadableWorkingTree(Vec<String>),
}

impl From<String> for LostRequirementsRefusal {
    fn from(what: String) -> Self {
        Self::Unreadable(what)
    }
}

struct ReferenceRequirement {
    id: String,
    canonical_path: String,
    content_path: String,
    body: String,
}

fn lost_requirements_check(
    root: &Path,
    record: Option<&ChangeRecord>,
    retry: &str,
    facts: Option<&DefaultBranchFacts>,
) -> Result<Option<String>, LostRequirementsRefusal> {
    // A specs directory outside the project is a configuration to fix, not a repository Git
    // cannot read: say so in the words `specsync check` uses, and send Git no such pathspec (the
    // tester's run on #1108 at 4ced5a26).
    let config = crate::config::load_config(root);
    let specs_dir = config.specs_dir.trim_end_matches('/');
    if !matches!(specs_dir, "" | ".") && normalize_project_path(specs_dir).is_err() {
        let file = config
            .config_path
            .as_deref()
            .map_or_else(|| ".specsync/config.toml".to_string(), |path| portable_project_path(root, path));
        return Err(LostRequirementsRefusal::Misconfigured(format!(
            "Coverage specs directory must remain beneath the project root: {}; set `specs_dir` in {file} to a directory inside the project, then run `{retry}` again",
            config.specs_dir
        )));
    }
    let base_commit = record.and_then(|record| record.base_commit.as_deref());
    let Some(reference) = lost_requirements_reference(root, base_commit, facts)? else {
        let note = if record.is_some() {
            "note: there is no default branch and no change base commit in HEAD's history, so lost canonical requirements were not checked (REQ-change-169)"
        } else {
            "there is no usable default branch, so lost canonical requirements were not checked (REQ-change-archived-requirement-loss-001)"
        };
        return Ok(Some(note.into()));
    };
    let short = &reference[..reference.len().min(12)];
    let prefix = requirement_repo_prefix(root).map_err(|error| format!("cannot read Git: {error}"))?;
    // What was canonical at the reference, on its own: only those files are read there
    // (REQ-change-175, #1112). An id is looked for in what is canonical now or was then (Codex on
    // #1108).
    let mut reference_scope = RequirementScope::default();
    let excluded_at_reference =
        add_reference_requirement_scope(root, &reference, &prefix, &mut reference_scope)?;
    let mut scope = requirement_scope(root);
    scope.extend(&reference_scope);
    let reference_pathspecs = reference_scope.pathspecs();
    // Nothing was canonical at the reference, so nothing can be lost; an empty pathspec list
    // would diff every path (corvid-agent and Codex on #1134).
    if reference_pathspecs.is_empty() {
        return Ok(None);
    }
    let mut args = vec![
        "diff",
        "--relative",
        "--name-only",
        "-z",
        "--no-renames",
        reference.as_str(),
        "--",
    ];
    args.extend(reference_pathspecs.iter().map(String::as_str));
    let changed = git_raw_utf8(root, &args)
        .ok_or_else(|| format!("Git cannot compare it with {short}"))?;
    let changed: BTreeSet<&str> = nul_separated(&changed).collect();
    let modes = reference_requirement_modes(root, &reference, &reference_scope, &excluded_at_reference)
        .ok_or_else(|| format!("cannot read the tree of {short}"))?;
    let mut at_reference = Vec::new();
    for (path, mode) in modes {
        // The canonical name may be unchanged when only a linked file's content changed.
        if mode != 0o120000 && !changed.contains(path.as_str()) {
            continue;
        }
        let (content_path, text) =
            historical_requirement_content(root, &reference, &prefix, &path, mode, &excluded_at_reference)
                .map_err(|error| format!("cannot read {path} at {short}: {error}"))?;
        for (id, body) in requirement_blocks(&text) {
            at_reference.push(ReferenceRequirement {
                id,
                canonical_path: path.clone(),
                content_path: content_path.clone(),
                body,
            });
        }
    }
    if at_reference.is_empty() {
        return Ok(None);
    }
    // A file canonical now or at the reference counts as present, so a directory is skipped only
    // when both exclude it: one the branch newly excludes keeps the ids it still holds (Codex on
    // #1108, third round).
    let excluded_both: BTreeSet<String> = excluded_requirement_directories(root)
        .intersection(&excluded_at_reference)
        .cloned()
        .collect();
    // Only the tracked ones count ("in none of the tracked ones in the working tree"): `change
    // check --commit` commits no file Git does not track, so a copy there keeps nothing (Codex on
    // #1108, fourth round; Leif's 'continue with 95% confidence').
    let WorkingRequirements { files: working, unreadable } =
        working_tree_requirement_blocks(root, &scope, &excluded_both);
    let mut args = vec!["ls-files", "-z", "--cached", "--"];
    let pathspecs = scope.pathspecs();
    args.extend(pathspecs.iter().map(String::as_str));
    let link_targets: BTreeSet<_> = working
        .iter()
        .flat_map(|entry| entry.chain.iter().skip(1).map(String::as_str))
        .chain(unreadable.iter().flat_map(|error| match error {
            WorkingRequirementReadError::Listing { .. } => [].as_slice(),
            WorkingRequirementReadError::File { chain, .. } => chain.as_slice(),
        }).map(String::as_str))
        .map(|path| format!(":(literal){path}"))
        .collect();
    args.extend(link_targets.iter().map(String::as_str));
    let tracked_listing = git_raw_utf8(root, &args)
        .ok_or_else(|| "Git cannot list the files it tracks".to_string())?;
    let tracked: BTreeSet<&str> = nul_separated(&tracked_listing)
        .filter(|path| is_scanned_requirements_path(path, &excluded_both))
        .collect();
    let present: BTreeSet<&str> = working
        .iter()
        .filter(|entry| entry.chain.iter().all(|path| tracked.contains(path.as_str())))
        .flat_map(|entry| entry.blocks.iter().map(|(id, _)| id.as_str()))
        .collect();
    let lost: Vec<_> = at_reference
        .iter()
        .filter(|entry| !present.contains(entry.id.as_str()))
        .collect();
    if lost.is_empty() {
        return Ok(None);
    }
    let selected_id = record.map(|record| record.id.as_str());
    let removed = removed_requirement_ids_on_branch(root, &reference, selected_id)?;
    let mut unaccounted: Vec<_> = lost
        .into_iter()
        .filter(|entry| !removed.contains(&entry.id))
        .collect();
    if unaccounted.is_empty() {
        return Ok(None);
    }
    // An unreadable requirement file may account for what appears lost. Untracked files and
    // directories with no tracked requirements cannot keep an ID.
    let mut unreadable: Vec<_> = unreadable
        .into_iter()
        .filter_map(|error| match error {
            WorkingRequirementReadError::File { chain, message } => chain
                .iter()
                .all(|path| tracked.contains(path.as_str()))
                .then_some(message),
            WorkingRequirementReadError::Listing { path, message } => {
                let prefix = if matches!(path.as_str(), "" | ".") { String::new() } else { format!("{path}/") };
                let tracked_canonical_descendant = tracked.range(prefix.as_str()..)
                    .take_while(|candidate| candidate.starts_with(&prefix))
                    .any(|candidate| is_requirements_file(candidate));
                (tracked.contains(path.as_str()) || tracked_canonical_descendant).then_some(message)
            }
        })
        .collect();
    unreadable.sort_unstable();
    unreadable.dedup();
    if !unreadable.is_empty() {
        return Err(LostRequirementsRefusal::UnreadableWorkingTree(unreadable));
    }
    unaccounted.sort_by(|a, b| natural_order(&a.id, &b.id).then_with(|| a.canonical_path.cmp(&b.canonical_path)));
    unaccounted.dedup_by(|a, b| a.id == b.id);
    let mut by_file: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for entry in &unaccounted {
        by_file.entry(entry.canonical_path.as_str()).or_default().push(entry.id.as_str());
    }
    let listed = by_file
        .iter()
        .map(|(path, ids)| format!("{} ({path})", ids.join(", ")))
        .collect::<Vec<_>>()
        .join("; ");
    let content_paths: BTreeSet<_> = unaccounted.iter().map(|entry| &entry.content_path).collect();
    let restore = content_paths
        .into_iter()
        .map(|path| format!("`git show {}`", shell_word(&format!("{short}:{prefix}{path}"))))
        .collect::<Vec<_>>()
        .join(", ");
    let renumbered = unaccounted
        .iter()
        .filter(|entry| !entry.body.is_empty())
        .filter_map(|entry| {
            working
                .iter()
                .flat_map(|file| &file.blocks)
                .find(|(other, text)| other != &entry.id && text == &entry.body)
                .map(|(other, _)| format!("{} reads as renumbered to {other}", entry.id))
        })
        .collect::<Vec<_>>();
    // A lost id kept only in a file Git does not track: the way out is to track it.
    let untracked = unaccounted
        .iter()
        .filter_map(|entry| {
            working
                .iter()
                .filter(|file| file.blocks.iter().any(|(id, _)| id == &entry.id))
                .flat_map(|file| &file.chain)
                .find(|path| !tracked.contains(path.as_str()))
                .map(|path| {
                    format!(
                        "{} depends on {path}, which Git does not track: `git add {}`",
                        entry.id,
                        shell_word(path)
                    )
                })
        })
        .collect::<Vec<_>>();
    let untracked_hint = if untracked.is_empty() {
        String::new()
    } else {
        format!(
            ". {}, then run `{retry}` again",
            untracked.join("; ")
        )
    };
    let renumber_hint = if renumbered.is_empty() {
        String::new()
    } else {
        format!(
            ". {}; a requirement id is permanent, so a renumbered requirement needs a `## REMOVED` item for its old id",
            renumbered.join("; ")
        )
    };
    // A lost id the default branch's tip no longer holds is a removal the default branch made,
    // brought in some other way than a merge (a cherry-pick, or the same edit made by hand). The
    // way out is to merge it, not to restore the block or approve a REMOVED delta (Leif's rule 3;
    // the tester's L2b). When the tip cannot be read, the general way out stands.
    let restore_or_remove = match record {
        Some(record) => format!(
            "restore each block from {short} ({restore} prints it), or remove it on purpose by naming it in a `## REMOVED` delta and approving the change again with `specsync change approve {}`",
            shell_word(&record.id)
        ),
        None => format!(
            "restore each block from {short} ({restore} prints it), or record and approve a change with a `## REMOVED` delta for an intentional removal"
        ),
    };
    let default_remediation = default_branch_requirement_ids(root, &scope).and_then(|(default, held)| {
        let (main_removed, others): (Vec<&str>, Vec<&str>) = unaccounted
            .iter()
            .map(|entry| entry.id.as_str())
            .partition(|lost| !held.contains(*lost));
        if main_removed.is_empty() {
            return None;
        }
        let merge_ref = shell_word(&default);
        let merge = format!(
            "{default} has removed {} too, so merge {default} into this branch (`git merge {merge_ref}`)",
            main_removed.join(", ")
        );
        let followup = if !others.is_empty() {
            format!(". For {}, {restore_or_remove}", others.join(", "))
        } else if record.is_none() {
            format!(": a removal merged from the default branch is not this branch's loss. To inspect the original blocks, run {restore}")
        } else {
            ": a removal merged from the default branch is not this branch's loss".to_string()
        };
        Some(format!("{merge}{followup}. Then run `{retry}`"))
    });
    let way_out = default_remediation.unwrap_or_else(|| {
        let mut way = restore_or_remove;
        if let Some(first) = way.get_mut(0..1) {
            first.make_ascii_uppercase();
        }
        format!("{way}, then `{retry}`")
    });
    Err(LostRequirementsRefusal::Lost(format!(
        "this branch lost canonical requirements that no approved `## REMOVED` delta names, compared with {short}: {listed}. {way_out}{untracked_hint}{renumber_hint}"
    )))
}

/// The default branch and the requirement ids its tip holds in the requirements files of `scope`
/// (outside the excluded directories); `None` when there is no default branch or Git cannot read
/// its tip.
fn default_branch_requirement_ids(
    root: &Path,
    scope: &RequirementScope,
) -> Option<(String, BTreeSet<String>)> {
    let default = lost_requirements_default_ref(root)?;
    let prefix = requirement_repo_prefix(root).ok()?;
    // The default branch's ids are read as it is configured: an id in a directory the branch newly
    // excludes is still the default branch's, so the way out never names a merge that changes
    // nothing (the tester's excl2 on #1108).
    let mut scope = scope.clone();
    let excluded = add_reference_requirement_scope(root, &default, &prefix, &mut scope).ok()?;
    let modes = reference_requirement_modes(root, &default, &scope, &excluded)?;
    let mut held = BTreeSet::new();
    for (path, mode) in modes {
        let (_, text) = historical_requirement_content(root, &default, &prefix, &path, mode, &excluded).ok()?;
        held.extend(requirement_blocks(&text).into_iter().map(|(id, _)| id));
    }
    Some((default, held))
}

/// The refusal REQ-change-169 gives `record`, for `change ship-status` (REQ-cmd-change-042):
/// none for an archived or retired change, which cannot be checked, finalized or shipped again
/// (REQ-cmd-change-045, #1113).
pub fn lost_requirements_refusal(root: &Path, record: &ChangeRecord) -> Option<String> {
    if matches!(record.state, ChangeState::Archived | ChangeState::Retired) {
        return None;
    }
    ensure_no_lost_requirements(root, record).err()
}

/// Real `ship` reports a preflight blocker before it calls finalize. Recheck that refusal under
/// the project lock so a completed or restored change cannot acquire a stale attempt.
pub(crate) fn record_ship_lost_requirements_refusal(
    root: &Path,
    id: &str,
    refusal: &str,
) -> Result<(), String> {
    let _lock = acquire_project_lock(root)?;
    crate::git_utils::invalidate_repository_facts();
    let record = load_change(root, id)?;
    if !matches!(record.state, ChangeState::Archived | ChangeState::Retired)
        && change_dir(root, id).is_dir()
        && lost_requirements_refusal(root, &record).as_deref() == Some(refusal)
    {
        record_refused_attempt(root, &record, refusal)?;
    }
    Ok(())
}
