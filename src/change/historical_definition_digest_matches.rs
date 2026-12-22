
/// Whether `module` owns `relative` today by the rule that signs acceptance entries for
/// `record`: its spec's `files:`, its canonical companions, or a configured `owns` path.
/// Production source that no declared module owns is not owned, not an error.
fn module_currently_owns_path(
    root: &Path,
    record: &ChangeRecord,
    relative: &str,
    module: &str,
    evidence: &GitEvidence,
) -> Result<bool, String> {
    match acceptance_input_owners(
        root,
        record,
        relative,
        &[],
        evidence,
        UnownedProductionSource::Reject,
    ) {
        Ok(owners) => Ok(owners.iter().any(|owner| owner == module)),
        Err(error) if error.contains("without deterministic canonical ownership") => Ok(false),
        Err(error) => Err(error),
    }
}

fn production_source_lacks_canonical_owner_with_evidence(
    root: &Path,
    record: &ChangeRecord,
    relative: &str,
    evidence: &GitEvidence,
) -> Result<bool, String> {
    if !path_is_production_source(root, relative) {
        return Ok(false);
    }
    // Reserved delivery metadata is signed with the exact delivery owner by design and
    // finalize accepts it, so it is not an unowned-production refusal (#1011).
    if path_is_recognized_delivery_metadata(relative) {
        return Ok(false);
    }
    let owners = acceptance_input_owners(
        root,
        record,
        relative,
        &[],
        evidence,
        UnownedProductionSource::Reject,
    );
    match owners {
        Ok(owners) => Ok(owners.iter().all(|owner| owner.starts_with("@exact:"))),
        Err(error) if error.contains("without deterministic canonical ownership") => Ok(true),
        Err(error) => Err(error),
    }
}

#[derive(Serialize)]
struct CorrectionDigestPayload<'a> {
    schema_version: u32,
    sequence: u64,
    change_id: &'a str,
    field: CorrectionField,
    original_value: &'a str,
    prior_effective_value: &'a str,
    corrected_value: &'a str,
    actor: &'a str,
    reason: &'a str,
    timestamp: u64,
    added_artifacts: &'a [ArtifactKind],
    superseded_definition_approval: &'a ApprovalRecord,
    superseded_closing_approval: &'a ApprovalRecord,
    prior_verification: &'a VerificationRecord,
}

fn canonical_correction_value(value: &str) -> Result<String, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "yes" | "y" | "true" | "1" => Ok("yes".into()),
        "no" | "n" | "false" | "0" => Ok("no".into()),
        _ => Err(format!(
            "unsupported correction value `{value}` (expected yes or no)"
        )),
    }
}

fn initial_correction_view_digest(record: &ChangeRecord) -> Result<String, String> {
    let mut digest = FramedDigest::new(CORRECTION_VIEW_DIGEST_DOMAIN);
    digest.frame(b"change-id", record.id.as_bytes());
    for field in [
        CorrectionField::PublicContract,
        CorrectionField::ArchitectureRisk,
    ] {
        let value = record
            .answers
            .get(field.as_str())
            .map(String::as_str)
            .unwrap_or("<missing>");
        if value != "<missing>" {
            canonical_correction_value(value)?;
        }
        digest.frame(field.as_str().as_bytes(), value.as_bytes());
    }
    let artifacts = serde_json::to_vec(&record.selected_artifacts)
        .map_err(|error| format!("failed to hash original artifact selection: {error}"))?;
    digest.frame(b"selected-artifacts", &artifacts);
    Ok(digest.finish())
}

fn corrected_view_digest(previous: &str, record: &CorrectionRecord) -> Result<String, String> {
    // The embedded approvals are hashed without their relayed decision (#633), as the review
    // digest is, so an older 6.x binary that drops the key computes the same digest.
    let record = &correction_digest_projection(record);
    let payload = CorrectionDigestPayload {
        schema_version: record.schema_version,
        sequence: record.sequence,
        change_id: &record.change_id,
        field: record.field,
        original_value: &record.original_value,
        prior_effective_value: &record.prior_effective_value,
        corrected_value: &record.corrected_value,
        actor: &record.actor,
        reason: &record.reason,
        timestamp: record.timestamp,
        added_artifacts: &record.added_artifacts,
        superseded_definition_approval: &record.superseded_definition_approval,
        superseded_closing_approval: &record.superseded_closing_approval,
        prior_verification: &record.prior_verification,
    };
    let payload = serde_json::to_vec(&payload)
        .map_err(|error| format!("failed to hash correction event: {error}"))?;
    let mut digest = FramedDigest::new(CORRECTION_VIEW_DIGEST_DOMAIN);
    digest.frame(b"prior-view", previous.as_bytes());
    digest.frame(b"correction", &payload);
    Ok(digest.finish())
}

fn validate_correction_approval_relays(corrections: &[CorrectionRecord]) -> Result<(), String> {
    ensure_read_relays_name_their_deciders(
        corrections.iter().flat_map(|correction| {
            [
                &correction.superseded_definition_approval,
                &correction.superseded_closing_approval,
            ]
            .map(|approval| (approval.actor.as_str(), approval.relayed_by.as_ref()))
        }),
        "the approval's actor",
    )
}

fn validate_correction_records(
    record: &ChangeRecord,
    corrections: &[CorrectionRecord],
) -> Result<EffectiveChangeDefinition, String> {
    if record.correction_count != corrections.len() as u64 {
        return Err(format!(
            "correction ledger length {} does not match state.json correction_count {}",
            corrections.len(),
            record.correction_count
        ));
    }
    validate_correction_approval_relays(corrections)?;
    let mut answers = record.answers.clone();
    let mut selected_artifacts = record.selected_artifacts.clone();
    let mut view_digest = initial_correction_view_digest(record)?;

    for (index, correction) in corrections.iter().enumerate() {
        let expected_sequence = index as u64 + 1;
        if correction.schema_version != 1 {
            return Err(format!(
                "unsupported correction schema version {} at sequence {expected_sequence}",
                correction.schema_version
            ));
        }
        if correction.sequence != expected_sequence {
            return Err(format!(
                "correction sequence is not contiguous: expected {expected_sequence}, found {}",
                correction.sequence
            ));
        }
        if correction.change_id != record.id {
            return Err(format!(
                "correction sequence {expected_sequence} belongs to `{}` instead of `{}`",
                correction.change_id, record.id
            ));
        }
        if correction.actor.trim().is_empty() || correction.reason.trim().is_empty() {
            return Err(format!(
                "correction sequence {expected_sequence} is missing its human actor or reason"
            ));
        }
        if correction.superseded_definition_approval.gate != "definition"
            || !is_terminal_approval(&correction.superseded_closing_approval)
            || !correction.prior_verification.passed
            || correction.superseded_definition_approval.digest
                != correction.prior_verification.contract_digest
        {
            return Err(format!(
                "correction sequence {expected_sequence} contains invalid prior gate evidence"
            ));
        }
        if correction.superseded_closing_approval.digest
            != closing_digest(record, &correction.prior_verification)
        {
            return Err(format!(
                "correction sequence {expected_sequence} prior closing evidence is inconsistent"
            ));
        }

        let field = correction.field.as_str();
        let original = record.answers.get(field).ok_or_else(|| {
            format!("accepted change is missing original `{field}` interview metadata")
        })?;
        canonical_correction_value(original)?;
        if correction.original_value != *original {
            return Err(format!(
                "correction sequence {expected_sequence} original `{field}` value does not match state.json"
            ));
        }
        let prior = answers.get(field).ok_or_else(|| {
            format!("correction sequence {expected_sequence} has no prior `{field}` value")
        })?;
        if correction.prior_effective_value != *prior {
            return Err(format!(
                "correction sequence {expected_sequence} prior `{field}` value breaks the append-only chain"
            ));
        }
        let corrected = canonical_correction_value(&correction.corrected_value)?;
        if corrected != correction.corrected_value
            || corrected == canonical_correction_value(prior)?
        {
            return Err(format!(
                "correction sequence {expected_sequence} must contain a changed canonical yes/no value"
            ));
        }

        let expected_added: Vec<ArtifactKind> = if corrected == "yes" {
            correction
                .field
                .required_artifacts()
                .iter()
                .filter(|artifact| !selected_artifacts.contains(artifact))
                .cloned()
                .collect()
        } else {
            Vec::new()
        };
        if correction.added_artifacts != expected_added {
            return Err(format!(
                "correction sequence {expected_sequence} has a non-monotonic or incomplete artifact selection"
            ));
        }
        if correction.prior_view_digest != view_digest {
            return Err(format!(
                "correction sequence {expected_sequence} prior view digest is invalid"
            ));
        }
        let expected_digest = corrected_view_digest(&view_digest, correction)?;
        if correction.corrected_view_digest != expected_digest {
            return Err(format!(
                "correction sequence {expected_sequence} corrected view digest is invalid"
            ));
        }

        answers.insert(field.into(), corrected);
        selected_artifacts.extend(expected_added);
        view_digest = expected_digest;
    }

    Ok(EffectiveChangeDefinition {
        answers,
        selected_artifacts,
        view_digest,
    })
}

fn validate_correction_records_for_prefix(
    record: &ChangeRecord,
    corrections: &[CorrectionRecord],
) -> Result<EffectiveChangeDefinition, String> {
    let mut prefix_record = record.clone();
    prefix_record.correction_count = corrections.len() as u64;
    validate_correction_records(&prefix_record, corrections)
}

fn load_correction_ledger(root: &Path, record: &ChangeRecord) -> Result<CorrectionLedger, String> {
    let path = find_change_dir(root, &record.id)?.join(CORRECTIONS_FILE);
    let ledger = match fs::symlink_metadata(&path) {
        Ok(_) => {
            let relative = strict_portable_project_path(root, &path)?;
            let evidence = git_regular_file_evidence(root, &BTreeSet::from([relative.clone()]))?;
            let entry = evidence.entry(&relative)?;
            if entry.payload.len() as u64 > MAX_CHANGE_ARTIFACT_BYTES {
                return Err(format!(
                    "correction ledger exceeds byte limit: {}",
                    path.display()
                ));
            }
            serde_json::from_slice(&entry.payload)
                .map_err(|error| format!("invalid correction ledger {}: {error}", path.display()))?
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => CorrectionLedger::default(),
        Err(error) => {
            return Err(format!(
                "failed to inspect correction ledger {}: {error}",
                path.display()
            ));
        }
    };
    if ledger.schema_version != 1 {
        return Err(format!(
            "unsupported correction ledger schema version {}",
            ledger.schema_version
        ));
    }
    // Validate claims before the trusted-history comparison projects their relays away.
    validate_correction_approval_relays(&ledger.corrections)?;
    validate_trusted_correction_history(root, record, &ledger)?;
    Ok(ledger)
}

pub fn effective_change_definition(
    root: &Path,
    record: &ChangeRecord,
) -> Result<EffectiveChangeDefinition, String> {
    let ledger = load_correction_ledger(root, record)?;
    validate_correction_records(record, &ledger.corrections)
}

fn validate_trusted_correction_history(
    root: &Path,
    record: &ChangeRecord,
    current: &CorrectionLedger,
) -> Result<(), String> {
    let Some(head) = git_output(root, &["rev-parse", "--verify", "HEAD"]) else {
        // A project that has not entered Git history has no trusted historical
        // anchor yet. Its local correction chain is still validated below by
        // `validate_correction_records`.
        return Ok(());
    };
    let mut references = vec![head];
    if let Some(remote_default) = remote_default_ref(root) {
        let remote_default_commit = format!("{remote_default}^{{commit}}");
        if let Some(resolved) = git_output(root, &["rev-parse", "--verify", &remote_default_commit])
        {
            references.push(resolved);
        }
    }
    references.sort();
    references.dedup();
    let shallow = clone_is_shallow(root);
    // A correction-free shallow tip is indistinguishable from a correction
    // that was accepted and rolled back below the shallow boundary. Require
    // history through the recorded base before trusting either case; only a
    // demonstrably new change at or after that boundary can safely pass.
    if shallow && !shallow_history_is_complete_for_change(root, record, &references)? {
        return Err(format!(
            "cannot validate append-only correction history for {} from an incomplete shallow Git checkout; fetch through its recorded base commit",
            record.id
        ));
    }
    let ledger_bytes = serde_json::to_vec(current)
        .map_err(|error| format!("failed to cache correction history validation: {error}"))?;
    let mut cache_digest = FramedDigest::new(b"specsync.trusted-correction-cache.v1");
    cache_digest.frame(b"root", root.to_string_lossy().as_bytes());
    cache_digest.frame(b"change-id", record.id.as_bytes());
    cache_digest.frame(b"references", references.join("\n").as_bytes());
    cache_digest.frame(b"shallow", if shallow { b"true" } else { b"false" });
    cache_digest.frame(b"ledger", &ledger_bytes);
    let cache_key = cache_digest.finish();
    let cache = TRUSTED_CORRECTION_HISTORY_CACHE.get_or_init(|| Mutex::new(BTreeSet::new()));
    if cache
        .lock()
        .map_err(|_| "trusted correction history cache is unavailable".to_string())?
        .contains(&cache_key)
    {
        return Ok(());
    }

    let active_directory = git_repo_relative_path(root, &format!("{CHANGES_PATH}/{}", record.id))?;
    let archive_root = git_repo_relative_path(root, ARCHIVE_PATH)?;
    let archive_glob = format!(
        ":(glob,top){}/**/*-{}/**",
        archive_root.trim_end_matches('/'),
        record.id
    );
    let active_corrections = format!("{active_directory}/{CORRECTIONS_FILE}");
    let archive_corrections_glob = format!(
        ":(glob,top){}/**/*-{}/{}",
        archive_root.trim_end_matches('/'),
        record.id,
        CORRECTIONS_FILE
    );
    let history_exclusion = shallow
        .then(|| record.base_commit.as_ref().map(|base| format!("^{base}")))
        .flatten();
    let mut probe_args = vec![
        "rev-list".to_string(),
        "--full-history".to_string(),
        "--max-count=1".to_string(),
    ];
    probe_args.extend(references.iter().cloned());
    if let Some(exclusion) = &history_exclusion {
        probe_args.push(exclusion.clone());
    }
    probe_args.extend([
        "--".to_string(),
        active_corrections.clone(),
        archive_corrections_glob.clone(),
    ]);
    let probe_refs: Vec<&str> = probe_args.iter().map(String::as_str).collect();
    let correction_probe = run_git_bounded(root, &probe_refs, None, 1024)
        .map_err(|error| format!("failed to probe trusted correction history: {error}"))?;
    if !correction_probe.status.success() {
        return Err("failed to probe trusted correction history".into());
    }
    if correction_probe.stdout.is_empty() {
        let mut cache = cache
            .lock()
            .map_err(|_| "trusted correction history cache is unavailable".to_string())?;
        if cache.len() >= 4096 {
            cache.clear();
        }
        cache.insert(cache_key);
        return Ok(());
    }
    let mut history_args = vec![
        "rev-list".to_string(),
        "--full-history".to_string(),
        format!("--max-count={}", MAX_TRUSTED_HISTORY_COMMITS + 1),
    ];
    history_args.extend(references.iter().cloned());
    if let Some(exclusion) = &history_exclusion {
        history_args.push(exclusion.clone());
    }
    history_args.extend([
        "--".to_string(),
        active_directory.clone(),
        archive_glob.clone(),
    ]);
    let history_refs: Vec<&str> = history_args.iter().map(String::as_str).collect();
    let output = run_git_bounded(root, &history_refs, None, MAX_GIT_COMMAND_OUTPUT_BYTES)
        .map_err(|error| format!("failed to inspect trusted correction history: {error}"))?;
    if !output.status.success() {
        return Err("failed to enumerate trusted correction history".into());
    }
    let commits: BTreeSet<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|commit| !commit.is_empty())
        .map(str::to_string)
        .collect();
    if commits.len() > MAX_TRUSTED_HISTORY_COMMITS {
        return Err(format!(
            "trusted correction history exceeds the deterministic {}-commit bound",
            MAX_TRUSTED_HISTORY_COMMITS
        ));
    }
    for commit in commits {
        for directory in historical_change_directories(root, &commit, &record.id)? {
            let Some(anchor) =
                closing_authenticated_correction_anchor(root, &commit, &directory, &record.id)?
            else {
                continue;
            };
            if current.corrections.len() < anchor.corrections.len() {
                return Err(format!(
                    "correction history rollback detected for {}: trusted commit {} preserves {} correction(s), but the current ledger has {}",
                    record.id,
                    commit,
                    anchor.corrections.len(),
                    current.corrections.len()
                ));
            }
            for (index, historical) in anchor.corrections.iter().enumerate() {
                // Compared as the correction digests read them, without embedded relays, so an
                // older 6.x binary that drops the key is not divergence (#971,
                // REQ-change-relay-compare-001). Every other field is compared exactly.
                let historical = serde_json::to_vec(&correction_digest_projection(historical))
                    .map_err(|error| {
                        format!("failed to canonicalize trusted correction history: {error}")
                    })?;
                let candidate =
                    serde_json::to_vec(&correction_digest_projection(&current.corrections[index]))
                        .map_err(|error| {
                            format!("failed to canonicalize current correction history: {error}")
                        })?;
                if candidate != historical {
                    return Err(format!(
                        "correction history divergence detected for {} at sequence {} from trusted commit {}",
                        record.id,
                        index + 1,
                        commit
                    ));
                }
            }
        }
    }
    let mut cache = cache
        .lock()
        .map_err(|_| "trusted correction history cache is unavailable".to_string())?;
    if cache.len() >= 4096 {
        cache.clear();
    }
    cache.insert(cache_key);
    Ok(())
}

fn shallow_history_is_complete_for_change(
    root: &Path,
    record: &ChangeRecord,
    references: &[String],
) -> Result<bool, String> {
    let Some(base) = record
        .base_commit
        .as_deref()
        .filter(|base| is_canonical_commit_id(base))
    else {
        return Ok(false);
    };
    let commit_object = format!("{base}^{{commit}}");
    if !crate::git_utils::output_after_child_exits(
        Command::new("git")
            .args(["cat-file", "-e", commit_object.as_str()])
            .current_dir(root),
    )
    .is_ok_and(|output| output.status.success())
    {
        return Ok(false);
    }
    if !historical_change_directories(root, base, &record.id)?.is_empty() {
        return Ok(false);
    }
    if !references.iter().all(|reference| {
        crate::git_utils::status_without_inherited_output(
            Command::new("git")
                .args(["merge-base", "--is-ancestor", base, reference])
                .current_dir(root),
        )
        .is_ok_and(|status| status.success())
    }) {
        return Ok(false);
    }
    let Some(shallow_path) = git_output(root, &["rev-parse", "--git-path", "shallow"]) else {
        return Ok(false);
    };
    let shallow_path = Path::new(&shallow_path);
    let shallow_path = if shallow_path.is_absolute() {
        shallow_path.to_path_buf()
    } else {
        root.join(shallow_path)
    };
    // not a project file read: the repository's own .git (a clone does not take this file from the remote)
    let boundaries = fs::read_to_string(&shallow_path).map_err(|error| {
        format!(
            "failed to read shallow Git boundaries {}: {error}",
            shallow_path.display()
        )
    })?;
    for boundary in boundaries.lines().filter(|line| !line.trim().is_empty()) {
        let reachable = references.iter().any(|reference| {
            crate::git_utils::status_without_inherited_output(
                Command::new("git")
                    .args(["merge-base", "--is-ancestor", boundary, reference])
                    .current_dir(root),
            )
            .is_ok_and(|status| status.success())
        });
        if reachable
            && !crate::git_utils::status_without_inherited_output(
                Command::new("git")
                    .args(["merge-base", "--is-ancestor", boundary, base])
                    .current_dir(root),
            )
            .is_ok_and(|status| status.success())
        {
            return Ok(false);
        }
    }
    Ok(true)
}

fn historical_change_directories(
    root: &Path,
    commit: &str,
    change_id: &str,
) -> Result<Vec<String>, String> {
    let active_state =
        git_repo_relative_path(root, &format!("{CHANGES_PATH}/{change_id}/state.json"))?;
    let archive_root = git_repo_relative_path(root, ARCHIVE_PATH)?;
    let active_state_pathspec = format!(":(top,literal){active_state}");
    let archive_root_pathspec = format!(":(top,literal){archive_root}");
    let output = crate::git_utils::output_after_child_exits(
        Command::new("git")
            .args([
                "ls-tree",
                "-z",
                "-r",
                "--full-name",
                "--name-only",
                commit,
                "--",
                active_state_pathspec.as_str(),
                archive_root_pathspec.as_str(),
            ])
            .current_dir(root),
    )
    .map_err(|error| format!("failed to inspect correction history at {commit}: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "failed to inspect trusted correction paths at commit {commit}"
        ));
    }
    let active_directory = active_state
        .strip_suffix("/state.json")
        .unwrap_or(active_state.as_str());
    let archive_prefix = format!("{}/", archive_root.trim_end_matches('/'));
    let archive_suffix = format!("-{change_id}/state.json");
    let mut directories = BTreeSet::new();
    for path in nul_terminated_git_paths(&output.stdout, "trusted correction paths")? {
        if path == active_state {
            directories.insert(active_directory.to_string());
        } else if path.starts_with(&archive_prefix)
            && path.ends_with(&archive_suffix)
            && let Some(directory) = path.strip_suffix("/state.json")
        {
            directories.insert(directory.to_string());
        }
    }
    Ok(directories.into_iter().collect())
}

fn closing_authenticated_correction_anchor(
    root: &Path,
    commit: &str,
    directory: &str,
    change_id: &str,
) -> Result<Option<CorrectionLedger>, String> {
    let Some(state_bytes) = git_file_at_commit(root, commit, &format!("{directory}/state.json"))?
    else {
        return Ok(None);
    };
    let Ok(state) = serde_json::from_slice::<ChangeRecord>(&state_bytes) else {
        return Ok(None);
    };
    if state.id != change_id
        || !matches!(state.state, ChangeState::Accepted | ChangeState::Archived)
        || !state.canonical_applied
        || state.correction_count == 0
    {
        return Ok(None);
    }
    let Some(correction_bytes) =
        git_file_at_commit(root, commit, &format!("{directory}/{CORRECTIONS_FILE}"))?
    else {
        return Ok(None);
    };
    let Ok(corrections) = serde_json::from_slice::<CorrectionLedger>(&correction_bytes) else {
        return Ok(None);
    };
    if corrections.schema_version != 1
        || corrections.corrections.len() as u64 != state.correction_count
        || validate_correction_records(&state, &corrections.corrections).is_err()
    {
        return Ok(None);
    }
    let Some(approval_bytes) =
        git_file_at_commit(root, commit, &format!("{directory}/approvals.json"))?
    else {
        return Ok(None);
    };
    let Some(verification_bytes) =
        git_file_at_commit(root, commit, &format!("{directory}/verification.json"))?
    else {
        return Ok(None);
    };
    let (Ok(approvals), Ok(verification)) = (
        serde_json::from_slice::<ApprovalLedger>(&approval_bytes),
        serde_json::from_slice::<VerificationRecord>(&verification_bytes),
    ) else {
        return Ok(None);
    };
    if !verification.passed || verification.acceptance_input_digest.is_none() {
        return Ok(None);
    }
    let correction_prefix = correction_prefix_digest(&state, &corrections.corrections)?;
    let definition_matches = resolve_definition_approval_event(
        &state,
        &approvals,
        &verification.contract_digest,
        None,
        &correction_prefix,
    )
    .is_ok();
    let closing_matches = latest_terminal_approval(&approvals)
        .is_some_and(|approval| approval.digest == closing_digest(&state, &verification));
    let contract_matches = historical_definition_digest_matches(
        root,
        commit,
        directory,
        &state,
        &corrections,
        &verification.contract_digest,
    )?;
    if !definition_matches || !closing_matches || !contract_matches {
        return Ok(None);
    }
    Ok(Some(corrections))
}

fn historical_definition_digest_matches(
    root: &Path,
    commit: &str,
    directory: &str,
    record: &ChangeRecord,
    corrections: &CorrectionLedger,
    expected: &str,
) -> Result<bool, String> {
    for explicit_false in [false, true] {
        let mut canonical_record = record.clone();
        canonical_record.state = ChangeState::Draft;
        canonical_record.canonical_applied = false;
        canonical_record.updated_at = 0;
        let mut record_bytes = serde_json::to_vec(&canonical_record)
            .map_err(|error| format!("failed to hash historical change state: {error}"))?;
        if explicit_false {
            let state = b"\"state\":\"draft\"";
            let Some(state_start) = record_bytes
                .windows(state.len())
                .position(|window| window == state)
            else {
                return Ok(false);
            };
            record_bytes.splice(
                state_start + state.len()..state_start + state.len(),
                b",\"canonical_applied\":false".iter().copied(),
            );
        }
        let effective = validate_correction_records(record, &corrections.corrections)?;
        let repo_prefix = git_repo_relative_path(root, "")?;
        let active_local_directory = format!("{CHANGES_PATH}/{}", record.id);
        let local_directory = if record.state == ChangeState::Archived {
            active_local_directory.as_str()
        } else {
            directory.strip_prefix(&repo_prefix).unwrap_or(directory)
        };
        let mut files = Vec::new();
        for artifact in &effective.selected_artifacts {
            files.push((
                format!("{directory}/{}", artifact.file_name()),
                format!("{local_directory}/{}", artifact.file_name()),
            ));
        }
        let delta_directory = format!("{directory}/deltas");
        let delta_pathspec = format!(":(top,literal){delta_directory}");
        let output = crate::git_utils::output_after_child_exits(
            Command::new("git")
                .args([
                    "ls-tree",
                    "-z",
                    "-r",
                    "--full-name",
                    "--name-only",
                    commit,
                    "--",
                    delta_pathspec.as_str(),
                ])
                .current_dir(root),
        )
        .map_err(|error| format!("failed to inspect historical deltas: {error}"))?;
        if !output.status.success() {
            return Ok(false);
        }
        for path in nul_terminated_git_paths(&output.stdout, "historical delta paths")? {
            let local_path = path
                .strip_prefix(directory)
                .and_then(|suffix| suffix.strip_prefix('/'))
                .map(|suffix| format!("{local_directory}/{suffix}"))
                .unwrap_or_else(|| path.strip_prefix(&repo_prefix).unwrap_or(&path).to_string());
            files.push((path.clone(), local_path));
        }
        let policy_path = git_repo_relative_path(root, POLICY_PATH)?;
        if let Some(policy_bytes) = git_file_at_commit(root, commit, &policy_path)?
            && let Ok(policy) = serde_json::from_slice::<SddPolicy>(&policy_bytes)
            && let Some(principles) = policy.principles_file
        {
            let local_path = strict_portable_relative_path(&principles)?;
            files.push((git_repo_relative_path(root, &local_path)?, local_path));
        }
        files.sort_by(|left, right| left.1.cmp(&right.1));
        files.dedup_by(|left, right| left.1 == right.1);

        let mut current_digest = FramedDigest::new(DEFINITION_DIGEST_DOMAIN);
        current_digest.frame(b"record", &record_bytes);
        let mut legacy_digest = FramedDigest::new(DEFINITION_DIGEST_DOMAIN);
        legacy_digest.frame(b"record", &record_bytes);
        let mut complete = true;
        for (repo_path, local_path) in files {
            let Some((mode, content)) = git_entry_at_commit(root, commit, &repo_path)? else {
                complete = false;
                break;
            };
            let kind: &[u8] = match mode {
                0o120000 => b"symlink",
                0o160000 => b"gitlink",
                _ => b"file",
            };
            let canonical = canonical_definition_artifact_payload(&local_path, &content);
            current_digest.entry(&local_path, kind, mode, &canonical);
            legacy_digest.entry(&local_path, kind, mode, &content);
        }
        if !complete {
            continue;
        }
        if !corrections.corrections.is_empty() {
            let repo_path = format!("{directory}/{CORRECTIONS_FILE}");
            let local_path = format!("{local_directory}/{CORRECTIONS_FILE}");
            let Some((mode, _)) = git_entry_at_commit(root, commit, &repo_path)? else {
                continue;
            };
            // The same projection the live definition digest hashes: the correction ledger
            // without its embedded relays (#927, REQ-change-relay-compare-001). No binary that
            // predates relayed decisions wrote one, so the legacy digest reads it the same way.
            let projected = CorrectionLedger {
                schema_version: corrections.schema_version,
                corrections: corrections
                    .corrections
                    .iter()
                    .map(correction_digest_projection)
                    .collect(),
            };
            let projected = json_content(&projected)?;
            current_digest.entry(&local_path, b"file", mode, projected.as_bytes());
            legacy_digest.entry(&local_path, b"file", mode, projected.as_bytes());
        }
        if current_digest.finish() == expected || legacy_digest.finish() == expected {
            return Ok(true);
        }
    }
    Ok(false)
}

fn git_entry_at_commit(
    root: &Path,
    commit: &str,
    path: &str,
) -> Result<Option<(u32, Vec<u8>)>, String> {
    let pathspec = format!(":(top,literal){path}");
    let output = crate::git_utils::output_after_child_exits(
        Command::new("git")
            .args([
                "ls-tree",
                "-z",
                "--full-name",
                commit,
                "--",
                pathspec.as_str(),
            ])
            .current_dir(root),
    )
    .map_err(|error| format!("failed to inspect trusted historical entry: {error}"))?;
    if !output.status.success() || output.stdout.is_empty() {
        return Ok(None);
    }
    let mut entries = output
        .stdout
        .split(|byte| *byte == b'\0')
        .filter(|entry| !entry.is_empty());
    let Some(entry) = entries.next() else {
        return Ok(None);
    };
    if entries.next().is_some() {
        return Ok(None);
    }
    let Some(separator) = entry.iter().position(|byte| *byte == b'\t') else {
        return Ok(None);
    };
    let metadata = std::str::from_utf8(&entry[..separator])
        .map_err(|_| "invalid UTF-8 in historical Git entry metadata".to_string())?;
    let listed_path = &entry[separator + 1..];
    if listed_path != path.as_bytes() {
        return Ok(None);
    }
    let mut fields = metadata.split_whitespace();
    let Some(mode) = fields.next() else {
        return Ok(None);
    };
    let Some(kind) = fields.next() else {
        return Ok(None);
    };
    if kind != "blob" {
        return Ok(None);
    }
    let mode = u32::from_str_radix(mode, 8)
        .map_err(|_| format!("invalid historical Git mode `{mode}`"))?;
    Ok(git_file_at_commit(root, commit, path)?.map(|content| (mode, content)))
}

fn nul_terminated_git_paths(output: &[u8], context: &str) -> Result<Vec<String>, String> {
    output
        .split(|byte| *byte == b'\0')
        .filter(|path| !path.is_empty())
        .map(|path| {
            std::str::from_utf8(path)
                .map(str::to_string)
                .map_err(|_| format!("invalid UTF-8 in {context}"))
        })
        .collect()
}

fn git_file_at_commit(root: &Path, commit: &str, path: &str) -> Result<Option<Vec<u8>>, String> {
    let object = format!("{commit}:{path}");
    let output = run_git_bounded(
        root,
        &["show", object.as_str()],
        None,
        MAX_CHANGE_ARTIFACT_BYTES as usize,
    )
    .map_err(|error| format!("failed to read trusted correction history: {error}"))?;
    if output.status.success() {
        Ok(Some(output.stdout))
    } else {
        Ok(None)
    }
}

pub fn correction_history(
    root: &Path,
    record: &ChangeRecord,
) -> Result<Vec<CorrectionRecord>, String> {
    let ledger = load_correction_ledger(root, record)?;
    validate_correction_records(record, &ledger.corrections)?;
    Ok(ledger.corrections)
}

pub fn correct_interview_metadata(
    root: &Path,
    id: &str,
    field: CorrectionField,
    value: String,
    actor: String,
    reason: String,
) -> Result<CorrectionResult, String> {
    let _lock = acquire_project_lock(root)?;
    let mut record = load_change(root, id)?;
    require_state(
        &record,
        &[ChangeState::Accepted],
        "correct accepted interview metadata",
    )?;
    if !record.canonical_applied {
        return Err("accepted metadata correction requires canonical application evidence".into());
    }
    let actor = normalize_actor(&actor, "metadata correction")?;
    let reason = reason.trim();
    if reason.is_empty() {
        return Err("metadata correction requires a non-empty reason passed with --reason".into());
    }
    let corrected_value = canonical_correction_value(&value)?;
    if record.no_spec_change && field == CorrectionField::PublicContract && corrected_value == "yes"
    {
        return Err(
            "cannot correct public_contract to yes on a no-spec change; use a successor change"
                .into(),
        );
    }

    ensure_definition_approval_valid(root, &record)?;
    // A correction writes new evidence and still requires the complete validated roster.
    let records = list_all_changes_checked(root)?;
    ensure_closing_approval_valid_against(root, &record, &records).map_err(|error| error.reason)?;
    let prior_verification = load_verification(root, &record)?;
    let approvals = load_approvals(root, &record)?;
    let superseded_definition_approval =
        effective_definition_approval(root, &record, &approvals)?.clone();
    let superseded_closing_approval = latest_terminal_approval(&approvals)
        .cloned()
        .ok_or_else(|| "accepted change is missing closing approval".to_string())?;

    let mut ledger = load_correction_ledger(root, &record)?;
    let effective = validate_correction_records(&record, &ledger.corrections)?;
    let original_value = record.answers.get(field.as_str()).cloned().ok_or_else(|| {
        format!(
            "accepted change is missing original `{}` interview metadata",
            field.as_str()
        )
    })?;
    canonical_correction_value(&original_value)?;
    let prior_effective_value = effective
        .answers
        .get(field.as_str())
        .cloned()
        .ok_or_else(|| format!("effective definition is missing `{}`", field.as_str()))?;
    if canonical_correction_value(&prior_effective_value)? == corrected_value {
        return Err(format!(
            "`{}` is already `{corrected_value}`; correction must change the effective value",
            field.as_str()
        ));
    }
    let added_artifacts: Vec<ArtifactKind> = if corrected_value == "yes" {
        field
            .required_artifacts()
            .iter()
            .filter(|artifact| !effective.selected_artifacts.contains(artifact))
            .cloned()
            .collect()
    } else {
        Vec::new()
    };
    let mut correction = CorrectionRecord {
        schema_version: 1,
        sequence: ledger.corrections.len() as u64 + 1,
        change_id: record.id.clone(),
        field,
        original_value,
        prior_effective_value,
        corrected_value,
        actor,
        reason: reason.into(),
        timestamp: now(),
        prior_view_digest: effective.view_digest,
        corrected_view_digest: String::new(),
        added_artifacts,
        superseded_definition_approval,
        superseded_closing_approval,
        prior_verification,
    };
    correction.corrected_view_digest =
        corrected_view_digest(&correction.prior_view_digest, &correction)?;
    ledger.corrections.push(correction.clone());

    record.state = ChangeState::Verifying;
    record.correction_count = ledger.corrections.len() as u64;
    record.updated_at = now();
    let effective_definition = validate_correction_records(&record, &ledger.corrections)?;
    let dir = change_dir(root, &record.id);
    let mut prepared = vec![
        (json_content_keeping_unknown_members(root, &dir.join(CORRECTIONS_FILE), &ledger).map(|content| (dir.join(CORRECTIONS_FILE), content))?),
        (json_content_keeping_unknown_members(root, &dir.join("state.json"), relay_gated_record(root, &dir, &record).as_ref()).map(|content| (dir.join("state.json"), content))?),
        (dir.join("change.md"), change_markdown_content(&record)),
    ];
    for artifact in &correction.added_artifacts {
        let path = dir.join(artifact.file_name());
        if !path.exists() {
            prepared.push((path, artifact_template(root, artifact, &record)));
        }
    }
    write_prepared_files(root, &prepared)?;
    let corrections = ledger.corrections;
    let summary = summarize_change(root, &record);
    Ok(CorrectionResult {
        change: record,
        correction,
        effective_definition,
        corrections,
        summary,
    })
}

fn ensure_reopened_definition_unchanged(root: &Path, record: &ChangeRecord) -> Result<(), String> {
    if !record.canonical_applied {
        return Ok(());
    }
    validate_acceptance_owner_correction_records(record)?;
    let approval_ledger = load_approvals(root, record)?;
    let correction_ledger = load_correction_ledger(root, record)?;
    validate_correction_records(record, &correction_ledger.corrections)?;
    if matches!(
        record.state,
        ChangeState::Implementing | ChangeState::Verifying
    ) && approval_ledger.reopenings.is_empty()
        && correction_ledger.corrections.is_empty()
        && latest_terminal_approval(&approval_ledger).is_none()
    {
        return Ok(());
    }

    let approval_position = |target: &ApprovalRecord| {
        approval_ledger.approvals.iter().rposition(|approval| {
            approval.gate == target.gate
                && approval.actor == target.actor
                && approval.timestamp == target.timestamp
                && approval.digest == target.digest
                && approval.note == target.note
        })
    };
    let correction_recovery = correction_ledger.corrections.last().and_then(|correction| {
        approval_position(&correction.superseded_closing_approval)
            .map(|position| (position, correction))
    });
    let reopen_recovery = approval_ledger.reopenings.last().and_then(|reopening| {
        approval_position(&reopening.superseded_approval).map(|position| (position, reopening))
    });

    match correction_recovery {
        Some((position, correction))
            if reopen_recovery
                .as_ref()
                .is_none_or(|(reopen_position, _)| position > *reopen_position) =>
        {
            let prior_count = correction.sequence.saturating_sub(1);
            let expected = &correction.prior_verification.contract_digest;
            if definition_digest_for_correction_count(root, record, prior_count, false)?
                == *expected
                || definition_digest_for_correction_count(root, record, prior_count, true)?
                    == *expected
            {
                return Ok(());
            }
            return Err(
                "cannot accept a correction after the previously accepted definition changed; restore prior artifacts and deltas or use a successor change"
                    .into(),
            );
        }
        _ => {}
    }

    if let Some((_, reopening)) = reopen_recovery {
        if definition_digest_matches(root, record, &reopening.prior_verification.contract_digest)? {
            return Ok(());
        }
        let mut original = record.clone();
        original.acceptance_owner_corrections.clear();
        if !record.acceptance_owner_corrections.is_empty()
            && definition_digest_matches(
                root,
                &original,
                &reopening.prior_verification.contract_digest,
            )?
        {
            validate_acceptance_owner_corrections_current(root, record)?;
            return Ok(());
        }
        return Err(
            "cannot accept a modified definition of an already-applied change; perform further spec changes in a new change workspace"
                .into(),
        );
    }

    Err(
        "cannot reaccept an already-applied change without audited reopen or correction evidence"
            .into(),
    )
}

fn is_terminal_approval(approval: &ApprovalRecord) -> bool {
    // Workflow v1 writes gate "acceptance". Same-PR finalization (workflow v2) writes
    // gate "finalization" with the same closing digest domain so reopen can supersede it.
    matches!(approval.gate.as_str(), "acceptance" | "finalization")
}

fn latest_terminal_approval(ledger: &ApprovalLedger) -> Option<&ApprovalRecord> {
    ledger
        .approvals
        .iter()
        .rev()
        .find(|approval| is_terminal_approval(approval))
}

fn load_verification_attempts(
    root: &Path,
    record: &ChangeRecord,
) -> Result<Vec<VerificationRecord>, String> {
    let history_path = change_dir(root, &record.id).join("verification-attempts.json");
    if !history_path.exists() {
        return Ok(Vec::new());
    }
    let content = crate::util::read_project_string(root, &history_path, crate::util::MAX_STATE_FILE_BYTES)
        .map_err(|error| format!("failed to read verification attempt history: {error}"))?;
    let history: VerificationAttemptLedger = serde_json::from_str(&content)
        .map_err(|error| format!("invalid verification attempt history: {error}"))?;
    if history.schema_version != 1 {
        return Err(format!(
            "unsupported verification attempt history schema version {}",
            history.schema_version
        ));
    }
    Ok(history.attempts)
}

/// Resolve the verification snapshot that authenticates the latest terminal closing approval.
///
/// After reopen→re-verify, `verification.json` is rewritten without acceptance fields and no
/// longer matches the closing approval. Reopen must bind to the historical attempt that the
/// closing approval actually signed, not the latest (pre-accept) re-verify tip.
fn verification_for_closing_approval(
    root: &Path,
    record: &ChangeRecord,
    closing: &ApprovalRecord,
    current: &VerificationRecord,
) -> Result<VerificationRecord, String> {
    if current.passed && closing.digest == closing_digest(record, current) {
        return Ok(current.clone());
    }
    let mut attempts = load_verification_attempts(root, record)?;
    attempts.push(current.clone());
    attempts.reverse();
    for attempt in attempts {
        if attempt.passed && closing.digest == closing_digest(record, &attempt) {
            return Ok(attempt);
        }
    }
    if record.workflow_version >= 2
        && let Ok(finalization) = load_finalization(root, record)
        && finalization.closing_digest == closing.digest
    {
        for attempt in load_verification_attempts(root, record)?
            .into_iter()
            .chain(std::iter::once(current.clone()))
            .rev()
        {
            if attempt.passed
                && finalization.contract_digest == attempt.contract_digest
                && finalization.workspace_digest == attempt.workspace_digest
                && finalization.closing_digest == closing_digest(record, &attempt)
            {
                return Ok(attempt);
            }
        }
    }
    Err(
        "accepted change closing approval does not match verification evidence; restore `verification.json` from trusted history that matches the latest acceptance/finalization approval, or re-accept after a successful reopen once delivery is stale"
            .into(),
    )
}

fn scoped_review_path(root: &Path, record: &ChangeRecord) -> PathBuf {
    change_dir(root, &record.id).join(SCOPED_REVIEW_FILE)
}

fn scoped_review_attempts_path(root: &Path, record: &ChangeRecord) -> PathBuf {
    change_dir(root, &record.id).join(SCOPED_REVIEW_ATTEMPTS_FILE)
}

fn load_scoped_review(root: &Path, record: &ChangeRecord) -> Result<ScopedReviewRecord, String> {
    let workspace = find_change_dir(root, &record.id)?;
    let path = workspace.join(SCOPED_REVIEW_FILE);
    let content = crate::util::read_project_string(root, &path, crate::util::MAX_STATE_FILE_BYTES)
        .map_err(|_| "independent scoped review evidence is missing".to_string())?;
    let review: ScopedReviewRecord = serde_json::from_str(&content).map_err(|error| {
        with_relayed_read_recovery(
            root,
            record,
            &path,
            format!("invalid independent scoped review evidence: {error}"),
        )
    })?;
    let attempts_path = workspace.join(SCOPED_REVIEW_ATTEMPTS_FILE);
    let attempts: ScopedReviewAttemptLedger = serde_json::from_str(
        &crate::util::read_project_string(root, &attempts_path, crate::util::MAX_STATE_FILE_BYTES)
            .map_err(|_| "append-only scoped review history is missing".to_string())?,
    )
    .map_err(|error| {
        with_relayed_read_recovery(
            root,
            record,
            &attempts_path,
            format!("invalid scoped review attempt history: {error}"),
        )
    })?;
    ensure_read_relays_name_their_deciders(
        [(review.reviewer.as_str(), review.relayed_by.as_ref())],
        "the review's reviewer",
    )
    .map_err(|message| with_relayed_read_recovery(root, record, &path, message))?;
    // Every attempt, not only the latest projection: earlier attempts stay uncommitted until ship
    // too, so no Git prefix check would notice an edited one (#900 review).
    ensure_read_relays_name_their_deciders(
        attempts
            .reviews
            .iter()
            .map(|attempt| (attempt.reviewer.as_str(), attempt.relayed_by.as_ref())),
        "the review's reviewer",
    )
    .map_err(|message| with_relayed_read_recovery(root, record, &attempts_path, message))?;
    validate_scoped_review_attempts(root, record, &attempts, &review)?;
    Ok(review)
}

/// How many scoped review attempts the change's `review-attempts.json` holds; `0` when it has none.
fn recorded_scoped_review_attempts(root: &Path, record: &ChangeRecord) -> Result<usize, String> {
    Ok(load_scoped_review_attempt_ledger(root, record)?.map_or(0, |ledger| ledger.reviews.len()))
}

fn load_scoped_review_attempt_ledger(
    root: &Path,
    record: &ChangeRecord,
) -> Result<Option<ScopedReviewAttemptLedger>, String> {
    let path = find_change_dir(root, &record.id)?.join(SCOPED_REVIEW_ATTEMPTS_FILE);
    if !path.exists() {
        return Ok(None);
    }
    let content = crate::util::read_project_string(root, &path, crate::util::MAX_STATE_FILE_BYTES)
        .map_err(|error| format!("failed to read scoped review history: {error}"))?;
    // The same relay checks and recovery `load_scoped_review` applies: send-back and the review
    // ordering read the attempts through here (#995 review).
    let ledger: ScopedReviewAttemptLedger = serde_json::from_str(&content).map_err(|error| {
        with_relayed_read_recovery(
            root,
            record,
            &path,
            format!("invalid scoped review attempt history: {error}"),
        )
    })?;
    ensure_read_relays_name_their_deciders(
        ledger
            .reviews
            .iter()
            .map(|attempt| (attempt.reviewer.as_str(), attempt.relayed_by.as_ref())),
        "the review's reviewer",
    )
    .map_err(|message| with_relayed_read_recovery(root, record, &path, message))?;
    Ok(Some(ledger))
}

/// Whether `review`, at `review_index` in the attempt history, was recorded after `send_back`
/// (CHANGE-12.e). A send-back that recorded how many attempts preceded it answers by position.
/// One recorded before that count existed answers by time, strictly, so a review in the same
/// second as the send-back does not count and needs one fresh review.
fn review_recorded_after_send_back(
    send_back: &SendBackRecord,
    review_index: Option<usize>,
    review: &ScopedReviewRecord,
) -> bool {
    match send_back.cancelled_review_attempts {
        Some(before) => review_index.is_some_and(|index| index >= before),
        None => review.timestamp > send_back.timestamp,
    }
}

fn validate_scoped_review_attempts(
    root: &Path,
    record: &ChangeRecord,
    attempts: &ScopedReviewAttemptLedger,
    review: &ScopedReviewRecord,
) -> Result<(), String> {
    validate_scoped_review_ledger_contents(root, record, attempts, review)?;
    validate_committed_scoped_review_history(root, record)?;
    let workspace = find_change_dir(root, &record.id)?;
    let mut historical_paths = vec![portable_project_path(
        root,
        &workspace.join(SCOPED_REVIEW_ATTEMPTS_FILE),
    )];
    if record.state == ChangeState::Archived {
        historical_paths.push(format!(
            "{CHANGES_PATH}/{}/{}",
            record.id, SCOPED_REVIEW_ATTEMPTS_FILE
        ));
    }
    for path in historical_paths {
        let repository_path = git_repo_relative_path(root, &path)?;
        let Some(bytes) = git_file_at_commit(root, "HEAD", &repository_path)? else {
            continue;
        };
        let committed: ScopedReviewAttemptLedger = serde_json::from_slice(&bytes)
            .map_err(|error| format!("invalid committed scoped review history: {error}"))?;
        if committed.schema_version != 1
            || attempts.reviews.len() < committed.reviews.len()
            || !reviews_match_ignoring_relays(
                &attempts.reviews[..committed.reviews.len()],
                &committed.reviews,
            )
        {
            return Err(
                "scoped review attempt history removed or rewrote committed evidence".into(),
            );
        }
        break;
    }
    Ok(())
}

fn validate_scoped_review_ledger_contents(
    root: &Path,
    record: &ChangeRecord,
    attempts: &ScopedReviewAttemptLedger,
    review: &ScopedReviewRecord,
) -> Result<(), String> {
    if attempts.schema_version != 1
        || attempts.reviews.is_empty()
        || attempts.reviews.last() != Some(review)
    {
        return Err(
            "scoped review projection does not match its append-only attempt history".into(),
        );
    }
    let approvals = load_approvals(root, record)?;
    for attempt in &attempts.reviews {
        if attempt.schema_version != 2
            || attempt.change_id != record.id
            || validate_scoped_reviewer_claim(&attempt.reviewer).is_err()
            || !scoped_review_provenance_valid(attempt)
        {
            return Err("scoped review attempt history contains invalid evidence".into());
        }
        // History, not currency: an attempt recorded before a send-back bound the approval that
        // send-back cancelled, and it stays valid evidence of that review (CHANGE-12.c). Whether
        // a review still counts is `scoped_review_currency`'s question (#914).
        historical_definition_approver_for_review(&approvals, attempt)?;
    }
    Ok(())
}

/// The approver of the live definition approval `review` binds. A definition approval a
/// send-back cancelled binds no current review (CHANGE-12.b).
fn definition_approver_for_review_contract<'a>(
    approvals: &'a ApprovalLedger,
    review: &ScopedReviewRecord,
) -> Result<&'a str, String> {
    definition_approver_bound_from(approvals, review, send_back_cancelled_prefix(approvals))
}

/// The approver of the definition approval `review` bound when it was recorded, counting one a
/// later send-back cancelled. For validating review history only; never for currency (#914).
fn historical_definition_approver_for_review<'a>(
    approvals: &'a ApprovalLedger,
    review: &ScopedReviewRecord,
) -> Result<&'a str, String> {
    definition_approver_bound_from(approvals, review, 0)
}

/// Binds `review` to a definition approval at ledger index `first` or later, directly or through
/// a scope adoption whose source approval is at `first` or later.
fn definition_approver_bound_from<'a>(
    approvals: &'a ApprovalLedger,
    review: &ScopedReviewRecord,
    first: usize,
) -> Result<&'a str, String> {
    if let Some(approval) = approvals.approvals.iter().skip(first).rev().find(|approval| {
        approval.gate == "definition"
            && (approval.digest == review.contract_digest
                || approval.definition_pair.as_ref().is_some_and(|pair| {
                    pair.current_digest == review.contract_digest
                        || pair.legacy_digest == review.contract_digest
                }))
    }) {
        return Ok(approval.actor.trim());
    }
    for adoption in approvals.scope_adoptions.iter().rev() {
        if adoption.adopted_scope_digest != review.contract_digest {
            continue;
        }
        let approval = approvals
            .approvals
            .get(adoption.source_approval_index as usize)
            .filter(|_| adoption.source_approval_index as usize >= first)
            .filter(|approval| approval.gate == "definition")
            .ok_or_else(|| {
                "scoped review scope-adoption approval identity is missing".to_string()
            })?;
        return Ok(approval.actor.trim());
    }
    Err("scoped review does not bind a recorded definition approval".into())
}

fn validate_committed_scoped_review_history(
    root: &Path,
    record: &ChangeRecord,
) -> Result<(), String> {
    let active_attempts = git_repo_relative_path(
        root,
        &format!(
            "{CHANGES_PATH}/{}/{}",
            record.id, SCOPED_REVIEW_ATTEMPTS_FILE
        ),
    )?;
    let mut ledger_paths = vec![active_attempts];
    let add_ledger_path = |path: String, paths: &mut Vec<String>| {
        if !paths.contains(&path) {
            paths.push(path);
        }
    };
    if record.state == ChangeState::Archived {
        let workspace = find_change_dir(root, &record.id)?;
        let archive_attempts = git_repo_relative_path(
            root,
            &portable_project_path(root, &workspace.join(SCOPED_REVIEW_ATTEMPTS_FILE)),
        )?;
        add_ledger_path(archive_attempts, &mut ledger_paths);
    }
    // A change has two homes, but over a reopen round trip it occupies several archive
    // DIRECTORIES: `reopen` moves the package out of a dated directory and the next `finalize`
    // creates one for the new close. The walk below reads "the ledger is absent from every path I
    // know" as deleted evidence, so a path set built only from where the package sits right now
    // reports the reopen's own move as a deletion -- which is what refused the second reopen of
    // any change, and what refused the first one from inside `reopen` itself, since `reopen`
    // un-archives BEFORE validating and `find_change_dir` then answers with the active workspace.
    // Every directory this change's package has occupied in reachable history is admitted instead.
    // A repository whose introduction index cannot be built (a shallow clone, say) degrades to the
    // narrower set, which is the behaviour that shipped.
    if let Ok(index) = archive_introduction_index(root)
        && let Some(introductions) = index.get(&record.id)
    {
        for introduction in introductions {
            add_ledger_path(
                format!("{}/{SCOPED_REVIEW_ATTEMPTS_FILE}", introduction.directory),
                &mut ledger_paths,
            );
        }
    }
    let mut history_paths = Vec::with_capacity(ledger_paths.len() * 2);
    for ledger_path in &ledger_paths {
        history_paths.push(ledger_path.clone());
        history_paths.push(
            ledger_path
                .strip_suffix(SCOPED_REVIEW_ATTEMPTS_FILE)
                .map(|prefix| format!("{prefix}{SCOPED_REVIEW_FILE}"))
                .ok_or_else(|| "invalid scoped review history path".to_string())?,
        );
    }

    let limits = lifecycle_validation_limits();
    let max_count = format!("--max-count={}", limits.scoped_review_max_descendants + 1);
    let mut arguments = vec![
        "rev-list",
        "--reverse",
        "--full-history",
        max_count.as_str(),
        "HEAD",
        "--",
    ];
    arguments.extend(history_paths.iter().map(String::as_str));
    let commits = scoped_review_git_text(root, &arguments)
        .map_err(|_| "failed to enumerate committed scoped-review history".to_string())?;
    let commits: Vec<&str> = commits.lines().filter(|line| !line.is_empty()).collect();
    if commits.len() > limits.scoped_review_max_descendants {
        return Err(format!(
            "scoped-review history exceeds the deterministic {}-commit bound",
            limits.scoped_review_max_descendants
        ));
    }

    for commit in commits {
        let current = scoped_review_location_at_commit(root, record, commit, &ledger_paths)?;
        let parents = scoped_review_git_text(root, &["rev-list", "--parents", "-n", "1", commit])
            .map_err(|_| format!("failed to load parents for review commit {commit}"))?;
        let fields: Vec<&str> = parents.split_whitespace().collect();
        if fields.first().copied() != Some(commit) {
            return Err(format!(
                "scoped-review history commit {commit} has ambiguous identity"
            ));
        }
        if fields.len().saturating_sub(1) > limits.scoped_review_max_parents {
            return Err(format!(
                "scoped-review history commit {commit} exceeds the deterministic {}-parent bound",
                limits.scoped_review_max_parents
            ));
        }
        if fields.len() == 1 {
            let allow_collapsed_archive = collapsed_scoped_review_archive_is_terminal(
                root,
                record,
                commit,
                current.as_ref(),
            )?;
            validate_scoped_review_history_transition(
                None,
                current.as_ref(),
                allow_collapsed_archive,
            )?;
            continue;
        }
        for parent in &fields[1..] {
            let previous = scoped_review_location_at_commit(root, record, parent, &ledger_paths)?;
            let allow_collapsed_archive = previous.is_none()
                && collapsed_scoped_review_archive_is_terminal(
                    root,
                    record,
                    commit,
                    current.as_ref(),
                )?;
            validate_scoped_review_history_transition(
                previous.as_ref(),
                current.as_ref(),
                allow_collapsed_archive,
            )?;
        }
    }
    Ok(())
}

fn scoped_review_location_at_commit(
    root: &Path,
    record: &ChangeRecord,
    commit: &str,
    ledger_paths: &[String],
) -> Result<Option<(String, ScopedReviewAttemptLedger)>, String> {
    let mut found = None;
    for ledger_path in ledger_paths {
        let Some(bytes) = scoped_review_file_at_commit(root, commit, ledger_path)? else {
            continue;
        };
        if found.is_some() {
            return Err(format!(
                "scoped-review history duplicates its ledger at commit {commit}"
            ));
        }
        let attempts: ScopedReviewAttemptLedger = serde_json::from_slice(&bytes)
            .map_err(|error| format!("invalid committed scoped review history: {error}"))?;
        let review_path = ledger_path
            .strip_suffix(SCOPED_REVIEW_ATTEMPTS_FILE)
            .map(|prefix| format!("{prefix}{SCOPED_REVIEW_FILE}"))
            .ok_or_else(|| "invalid scoped review history path".to_string())?;
        let review_bytes = scoped_review_file_at_commit(root, commit, &review_path)?
            .ok_or_else(|| format!("scoped-review history is missing review.json at {commit}"))?;
        let review: ScopedReviewRecord = serde_json::from_slice(&review_bytes)
            .map_err(|error| format!("invalid committed scoped review evidence: {error}"))?;
        validate_scoped_review_ledger_contents(root, record, &attempts, &review)?;
        found = Some((ledger_path.clone(), attempts));
    }
    Ok(found)
}

fn validate_scoped_review_history_transition(
    previous: Option<&(String, ScopedReviewAttemptLedger)>,
    current: Option<&(String, ScopedReviewAttemptLedger)>,
    allow_collapsed_archive: bool,
) -> Result<(), String> {
    let Some((current_path, current_ledger)) = current else {
        return Err("scoped review history deleted committed evidence".into());
    };
    let Some((previous_path, previous_ledger)) = previous else {
        // First appearance may include multiple reviews when a squash/rebase
        // introduced the ledger in one commit (e.g. post-merge history on main).
        // Append-only transitions still hold from this point forward.
        if !current_ledger.reviews.is_empty() || allow_collapsed_archive {
            return Ok(());
        }
        return Err("scoped review history did not begin with one append".into());
    };
    // A change has exactly two homes: the active workspace and the archive.
    // Evidence moves between them twice in a full round trip — `finalize`
    // carries it active -> archive, and `reopen` carries the same bytes back
    // archive -> active. Only the first direction was admitted, so the walk
    // reached a reopen commit, saw an unchanged ledger at a path it did not
    // recognise, and refused (#540). The refusal surfaced at the NEXT
    // finalize rather than at the reopen, because it comes from a walk over
    // committed history and not from the command performing the move —
    // which is also why re-running `review` could never clear it.
    //
    // A move to any third location is still refused: this admits the two
    // canonical homes, not arbitrary relocation. Archive -> archive is one of
    // them: a reopen round trip closes into a directory dated by the day of the
    // second close, which need not be the first close's directory.
    let moved_within_archive = previous_path.contains(".specsync/archive/changes/")
        && current_path.contains(".specsync/archive/changes/");
    let moved_to_archive = previous_path.contains(".specsync/changes/")
        && current_path.contains(".specsync/archive/changes/");
    let moved_to_active = previous_path.contains(".specsync/archive/changes/")
        && current_path.contains(".specsync/changes/");
    if current_path != previous_path
        && !(moved_to_archive || moved_to_active || moved_within_archive)
    {
        return Err("scoped review history moved evidence outside finalization".into());
    }
    if current_ledger.schema_version == previous_ledger.schema_version
        && reviews_match_ignoring_relays(&current_ledger.reviews, &previous_ledger.reviews)
    {
        return Ok(());
    }
    // Appending a review and moving the package can land in ONE commit: the whole
    // `review` + `finalize` pair is routinely committed together, and after a reopen the
    // previous home is already in history, so the append no longer arrives as a first
    // appearance. Growth is still append-only — every review the parent committed has to
    // survive byte-identical — and only the count restriction is relaxed across a move,
    // where a squash can legitimately collapse several attempts into one commit.
    let appended_only = current_ledger.reviews.len() > previous_ledger.reviews.len()
        && reviews_match_ignoring_relays(
            &current_ledger.reviews[..previous_ledger.reviews.len()],
            &previous_ledger.reviews,
        );
    if appended_only
        && (current_path != previous_path
            || current_ledger.reviews.len() == previous_ledger.reviews.len() + 1)
    {
        return Ok(());
    }
    Err("scoped review history removed or rewrote committed evidence".into())
}

fn collapsed_scoped_review_archive_is_terminal(
    root: &Path,
    record: &ChangeRecord,
    commit: &str,
    current: Option<&(String, ScopedReviewAttemptLedger)>,
) -> Result<bool, String> {
    let Some((ledger_path, ledger)) = current else {
        return Ok(false);
    };
    if ledger.reviews.len() < 2 || !ledger_path.contains(".specsync/archive/changes/") {
        return Ok(false);
    }
    let Some(directory) = ledger_path.strip_suffix(SCOPED_REVIEW_ATTEMPTS_FILE) else {
        return Ok(false);
    };
    let read =
        |name: &str| scoped_review_file_at_commit(root, commit, &format!("{directory}{name}"));
    let Some(state_bytes) = read("state.json")? else {
        return Ok(false);
    };
    let Some(accepted_bytes) = read("accepted-state.json")? else {
        return Ok(false);
    };
    let Some(finalization_bytes) = read("finalization.json")? else {
        return Ok(false);
    };
    let Some(review_bytes) = read(SCOPED_REVIEW_FILE)? else {
        return Ok(false);
    };
    let Ok(state) = serde_json::from_slice::<ChangeRecord>(&state_bytes) else {
        return Ok(false);
    };
    let Ok(accepted) = serde_json::from_slice::<ChangeRecord>(&accepted_bytes) else {
        return Ok(false);
    };
    let Ok(finalization) = serde_json::from_slice::<FinalizationRecord>(&finalization_bytes) else {
        return Ok(false);
    };
    let Ok(review) = serde_json::from_slice::<ScopedReviewRecord>(&review_bytes) else {
        return Ok(false);
    };
    let review_digest = scoped_review_digest(&review)?;
    Ok(state.id == record.id
        && state.state == ChangeState::Archived
        && state.workflow_version >= 2
        && accepted.id == record.id
        && accepted.state == ChangeState::Accepted
        && accepted.workflow_version >= 2
        && finalization.schema_version == 2
        && finalization.change_id == record.id
        && finalization.contract_digest == review.contract_digest
        && finalization.workspace_digest == review.workspace_digest
        && finalization.review_digest == review_digest
        && ledger.reviews.last() == Some(&review))
}

fn load_finalization(root: &Path, record: &ChangeRecord) -> Result<FinalizationRecord, String> {
    let path = find_change_dir(root, &record.id)?.join("finalization.json");
    let content = crate::util::read_project_string(root, &path, crate::util::MAX_STATE_FILE_BYTES)
        .map_err(|_| "same-PR finalization evidence is missing".to_string())?;
    serde_json::from_str(&content)
        .map_err(|error| format!("invalid same-PR finalization evidence: {error}"))
}

fn finalization_digest(finalization: &FinalizationRecord) -> String {
    let mut digest = FramedDigest::new(FINALIZATION_DIGEST_DOMAIN);
    digest.frame(b"change-id", finalization.change_id.as_bytes());
    digest.frame(
        b"implementation-commit",
        finalization.implementation_commit.as_bytes(),
    );
    digest.frame(
        b"implementation-tree",
        finalization.implementation_tree.as_bytes(),
    );
    digest.frame(b"contract", finalization.contract_digest.as_bytes());
    digest.frame(b"workspace", finalization.workspace_digest.as_bytes());
    digest.frame(b"closing", finalization.closing_digest.as_bytes());
    digest.frame(b"review", finalization.review_digest.as_bytes());
    digest.finish()
}

const FINALIZATION_IMPLEMENTATION_MISSING: &str =
    "finalization implementation commit is unavailable and no exact surviving archive tree authenticates it";

/// Check the recorded implementation independently of the surviving archive-tree fallback.
fn finalization_implementation_is_available(
    root: &Path,
    finalization: &FinalizationRecord,
) -> Result<bool, String> {
    let implementation_expression = format!("{}^{{commit}}", finalization.implementation_commit);
    let resolved = git_output(
        root,
        &[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &implementation_expression,
        ],
    );
    let Some(resolved) = resolved else {
        return Ok(false);
    };
    if resolved != finalization.implementation_commit {
        return Err("finalization implementation commit is not canonical".into());
    }
    let tree_expression = format!("{}^{{tree}}", finalization.implementation_commit);
    let tree = git_output(
        root,
        &[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &tree_expression,
        ],
    )
    .ok_or_else(|| "finalization implementation tree is unavailable".to_string())?;
    if tree != finalization.implementation_tree {
        return Err("finalization implementation tree does not match its commit".into());
    }
    Ok(true)
}

fn validate_finalization_evidence(
    root: &Path,
    record: &ChangeRecord,
    verification: &VerificationRecord,
) -> Result<FinalizationRecord, String> {
    validate_finalization_evidence_with_review_binding(root, record, verification, false)
}

/// Only the audited reopen helper can request the recorded mismatch mode. It never
/// authenticates the old review for acceptance or archive.
fn validate_finalization_evidence_with_review_binding(
    root: &Path,
    record: &ChangeRecord,
    verification: &VerificationRecord,
    recorded_workspace_mismatch: bool,
) -> Result<FinalizationRecord, String> {
    let finalization = load_finalization(root, record)?;
    if finalization.schema_version != 2 || finalization.change_id != record.id {
        return Err("same-PR finalization has the wrong schema or change identity".into());
    }
    if finalization.contract_digest != verification.contract_digest
        || finalization.workspace_digest != verification.workspace_digest
        || finalization.closing_digest != closing_digest(record, verification)
    {
        return Err("same-PR finalization does not bind the accepted verification evidence".into());
    }
    let implementation_commit_available = finalization_implementation_is_available(root, &finalization)?;
    if !implementation_commit_available
        && (record.state != ChangeState::Archived
            || !archived_finalization_tree_is_recorded(root, record)?)
    {
        return Err(FINALIZATION_IMPLEMENTATION_MISSING.into());
    }
    let review = load_scoped_review(root, record)?;
    if review.schema_version != 2
        || review.change_id != record.id
        || validate_scoped_reviewer_claim(&review.reviewer).is_err()
        || !scoped_review_provenance_valid(&review)
        || review.verdict != ScopedReviewVerdict::Pass
        || review.contract_digest != verification.contract_digest
        || review.execution_digest != verification.execution_digest
        || (!recorded_workspace_mismatch && review.workspace_digest != verification.workspace_digest)
    {
        return Err("finalization scoped review does not bind the accepted verification".into());
    }
    if recorded_workspace_mismatch && review.workspace_digest == verification.workspace_digest {
        return Err("recorded recovery requires a mismatched review workspace".into());
    }
    // A mismatched historical review is explicitly NOT accepted as current or ancestral.
    // The reopen-only caller retains it at its exact remote-default Git anchor instead.
    if implementation_commit_available && !recorded_workspace_mismatch {
        if !is_canonical_commit_id(&review.implementation_commit) {
            return Err("scoped review implementation commit is not a full commit id".into());
        }
        let review_ancestor = run_git_bounded(
            root,
            &[
                "merge-base",
                "--is-ancestor",
                &review.implementation_commit,
                &finalization.implementation_commit,
            ],
            None,
            1024,
        )?;
        if !review_ancestor.status.success() {
            return Err("finalization implementation is outside the scoped-review history".into());
        }
    }
    // The reopen-only mode retains the whole mismatched historical review as
    // untrusted, including its claimed hash. It grants no acceptance authority.
    // Finalization's own digest and every non-review integrity check stay strict.
    if !recorded_workspace_mismatch && scoped_review_digest(&review)? != finalization.review_digest {
        return Err("finalization scoped-review digest does not match review.json".into());
    }
    if finalization_digest(&finalization) != finalization.finalization_digest {
        return Err("same-PR finalization digest is invalid".into());
    }
    Ok(finalization)
}

/// Recover a recorded invalid terminal claim without granting it acceptance authority.
/// Current definition/execution and closing approval checks have already run in reopen.
fn recorded_review_workspace_mismatch_anchor(
    root: &Path,
    record: &ChangeRecord,
    verification: &VerificationRecord,
) -> Result<String, String> {
    if record.state != ChangeState::Accepted || record.workflow_version < 2 {
        return Err("recorded review recovery requires an active workflow-v2 accepted record".into());
    }
    let reference = remote_default_ref(root)
        .ok_or_else(|| "recorded review recovery requires remote-default Git evidence".to_string())?;
    let anchor = git_output(root, &["rev-parse", "--verify", &format!("{reference}^{{commit}}")])
        .ok_or_else(|| "recorded review recovery cannot resolve the remote-default commit".to_string())?;
    ensure_git_ancestor(root, &anchor, "HEAD", "recorded review recovery")?;
    let workspace = find_change_dir(root, &record.id)?;
    if workspace != change_dir(root, &record.id) {
        return Err("recorded review recovery requires the original active package".into());
    }
    let project_subtree = strict_portable_project_path(root, &workspace)?;
    let repository_subtree = git_repo_relative_path(root, &project_subtree)?;
    let current = archive_workspace_snapshot(root, &workspace, &project_subtree)?;
    if current.is_empty()
        || current.values().any(|(mode, bytes)| {
            !matches!(mode, 0o100644 | 0o100755) || bytes.len() as u64 > MAX_CHANGE_ARTIFACT_BYTES
        })
    {
        return Err("recorded review recovery requires bounded regular package files".into());
    }
    let recorded = git_tree_snapshot(root, &anchor, &repository_subtree)?;
    if current != recorded {
        return Err("recorded review recovery requires the entire unchanged remote-default package".into());
    }
    // Only the exactly recorded historical review is downgraded as untrusted.
    // Identity, schema, definition/execution, closing and finalization hashes stay strict.
    validate_finalization_evidence_with_review_binding(root, record, verification, true)?;
    Ok(anchor)
}

/// Why a recorded scoped review is, or is not, current — split three ways.
///
/// `scoped_review_is_current` answers with a bare `bool`, and every caller that only needs
/// a gate keeps using it. But `false` collapses two different answers, and `ship-status`
/// needs them apart (#743): a review whose CONTENT no longer matches the tree is a decided
/// negative the reader can act on, while a review whose descendant walk could not run at all
/// is an *unavailable* guarantee. #694 states the standard — "an unavailable guarantee
/// reported as a satisfied one is worse than the current failure" — and no predicate that
/// cannot tell the two apart can honour it.
///
/// This type deliberately does NOT decide what a caller should do about `Unavailable`. That
/// is #694's open question. It only makes the distinction sayable, so that the one caller
/// which reported an unavailable guarantee as a satisfied one can stop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScopedReviewCurrency {
    /// Every check the review carries was evaluated, and every one agreed with this tree.
    Current,
    /// A decided negative: a recorded digest no longer matches, or the descendant walk ran
    /// and caught a change it forbids. The payload names what moved.
    Stale(String),
    /// The question could not be answered at all. A squash rewrites
    /// `review.implementation_commit`, so `implementation_commit..HEAD` is not a range and
    /// the descendant walk never runs — the guarantee is unobtainable, not violated.
    Unavailable(String),
}

impl ScopedReviewCurrency {
    /// Why, for the callers that render a blocker or a warning.
    ///
    /// Reader-facing *labels* deliberately live with the reporter rather than here: the one
    /// reporter that needs them also has to name "no review at all" and "a review that could
    /// not be read", which are questions about the artifact rather than about its currency.
    pub fn reason(&self) -> Option<&str> {
        match self {
            Self::Current => None,
            Self::Stale(reason) | Self::Unavailable(reason) => Some(reason.as_str()),
        }
    }
}

/// Classifies a recorded scoped review against the current tree.
///
/// The ordering is deliberate and follows #689: CONTENT first, history last. A review whose
/// digests already disagree is stale for a reason the reader can act on today, and answering
/// "the walk was unavailable" about it would be true but useless. Only once the content
/// agrees does the walk's own availability become the interesting question.
fn scoped_review_currency(
    root: &Path,
    record: &ChangeRecord,
    review: &ScopedReviewRecord,
) -> ScopedReviewCurrency {
    if review.schema_version != 2 {
        return ScopedReviewCurrency::Stale(
            "the recorded review uses an unsupported schema version".into(),
        );
    }
    if review.change_id != record.id {
        return ScopedReviewCurrency::Stale(format!(
            "the recorded review belongs to change `{}`",
            review.change_id
        ));
    }
    if let Err(error) = validate_scoped_reviewer_claim(&review.reviewer) {
        return ScopedReviewCurrency::Stale(format!(
            "the recorded reviewer claim is not usable ({error})"
        ));
    }
    if !scoped_review_provenance_valid(review) {
        return ScopedReviewCurrency::Stale(
            "the recorded review provenance is not the required scoped-review check".into(),
        );
    }
    if review.verdict != ScopedReviewVerdict::Pass {
        return ScopedReviewCurrency::Stale("the recorded review verdict is not a pass".into());
    }
    // A definition approval a send-back cancelled binds no current review (CHANGE-12.b). Review
    // history may still bind it, which is what keeps that history readable (#914).
    match load_approvals(root, record) {
        Ok(approvals) => {
            if definition_approver_for_review_contract(&approvals, review).is_err() {
                return ScopedReviewCurrency::Stale(
                    "the review binds only a definition approval a later send-back cancelled"
                        .into(),
                );
            }
            // A send-back also cancels every review recorded before it, even when the scope comes
            // back unchanged and the re-approval has the same digest (CHANGE-12.e, #960).
            if let Some(send_back) = approvals.send_backs.last() {
                let review_index = match load_scoped_review_attempt_ledger(root, record) {
                    Ok(ledger) => ledger.and_then(|ledger| {
                        ledger.reviews.iter().rposition(|attempt| attempt == review)
                    }),
                    Err(error) => {
                        return ScopedReviewCurrency::Unavailable(format!(
                            "the scoped review history could not be read ({error})"
                        ));
                    }
                };
                if !review_recorded_after_send_back(send_back, review_index, review) {
                    return ScopedReviewCurrency::Stale(
                        "the review was recorded before the change was last sent back".into(),
                    );
                }
            }
        }
        Err(error) => {
            return ScopedReviewCurrency::Unavailable(format!(
                "the approval ledger could not be read ({error})"
            ));
        }
    }
    match definition_digest_matches(root, record, &review.contract_digest) {
        Ok(true) => {}
        Ok(false) => {
            return ScopedReviewCurrency::Stale(
                "the change contract changed after the review was recorded".into(),
            );
        }
        Err(error) => {
            return ScopedReviewCurrency::Unavailable(format!(
                "the change contract digest could not be computed ({error})"
            ));
        }
    }
    if record.workflow_version >= 2 {
        match execution_digest(root, record) {
            Ok(expected) if review.execution_digest.as_deref() == Some(expected.as_str()) => {}
            Ok(_) => {
                return ScopedReviewCurrency::Stale(
                    "the verification evidence changed after the review was recorded".into(),
                );
            }
            Err(error) => {
                return ScopedReviewCurrency::Unavailable(format!(
                    "the verification execution digest could not be computed ({error})"
                ));
            }
        }
    }
    match project_input_digest(root) {
        Ok(digest) if digest == review.workspace_digest => {}
        Ok(_) => {
            return ScopedReviewCurrency::Stale(
                "the reviewed project files changed after the review was recorded".into(),
            );
        }
        Err(error) => {
            return ScopedReviewCurrency::Unavailable(format!(
                "the project input digest could not be computed ({error})"
            ));
        }
    }
    review_commit_currency(root, record, review)
}

/// Whether an archived change's package directory differs from `HEAD`: its `state.json` is not
/// tracked (a package Git ignores is untracked too), or files under it are modified, staged or
/// untracked. Two Git calls limited to the package, never the whole tree. When Git can't
/// answer, it counts as uncommitted, so the full check runs as before.
fn archived_package_is_uncommitted(root: &Path, record: &ChangeRecord) -> bool {
    let Ok(package) = find_change_dir(root, &record.id) else {
        return true;
    };
    let Ok(package) = git_repo_relative_path(root, &portable_project_path(root, &package)) else {
        return true;
    };
    let pathspec = format!(":(top,literal){package}");
    let state = format!(":(top,literal){package}/state.json");
    match run_git_bounded(
        root,
        &["ls-files", "-z", "--", state.as_str()],
        None,
        MAX_GIT_COMMAND_OUTPUT_BYTES,
    ) {
        Ok(output) if output.status.success() && !output.stdout.is_empty() => {}
        _ => return true,
    }
    match run_git_bounded(
        root,
        &[
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
            "--ignore-submodules=all",
            "--",
            pathspec.as_str(),
        ],
        None,
        MAX_GIT_COMMAND_OUTPUT_BYTES,
    ) {
        Ok(output) if output.status.success() => !output.stdout.is_empty(),
        _ => true,
    }
}

fn scoped_review_is_current(
    root: &Path,
    record: &ChangeRecord,
    review: &ScopedReviewRecord,
) -> bool {
    scoped_review_currency(root, record, review) == ScopedReviewCurrency::Current
}

/// The scoped-review twin of `recorded_verification_is_current`, for callers holding only a
/// record. `None` means no usable review record was found at all — a different question from
/// currency, and one the caller has to keep asking separately.
pub fn recorded_scoped_review_currency(
    root: &Path,
    record: &ChangeRecord,
) -> Option<ScopedReviewCurrency> {
    load_scoped_review(root, record)
        .ok()
        .map(|review| scoped_review_currency(root, record, &review))
}

fn review_commit_is_current(
    root: &Path,
    record: &ChangeRecord,
    review: &ScopedReviewRecord,
) -> bool {
    review_commit_currency(root, record, review) == ScopedReviewCurrency::Current
}

fn run_scoped_review_git(root: &Path, args: &[&str]) -> Result<BoundedCommandOutput, String> {
    let limits = lifecycle_validation_limits();
    memoized_configured_git(root, args, None, limits.git_max_output_bytes, |command, input| {
        run_git_command_bounded_with_deadline(
            command,
            args,
            input,
            limits.git_max_output_bytes,
            Duration::from_secs(limits.git_timeout_seconds),
        )
    })
}

fn scoped_review_file_at_commit(
    root: &Path,
    commit: &str,
    path: &str,
) -> Result<Option<Vec<u8>>, String> {
    let key = (commit.to_string(), path.to_string());
    if let Some(cached) = read_scope_value(root, |scope| scope.scoped_review_files.get(&key).cloned()) {
        return Ok(cached);
    }
    if let Some(cached) = memoized_immutable_file(root, commit, path) {
        return Ok(cached);
    }
    // In a partial clone, what this read needs is downloaded first, once (REQ-change-172).
    ensure_partial_clone_objects(root);
    let object = format!("{commit}:{path}");
    // The trailing `--` makes Git parse `object` as a revision only. Without it, a missing path
    // holding glob characters (a project in `app[1]/`) falls back to a pathspec, prints nothing
    // and exits 0, which would read as an empty file that exists.
    let output = run_scoped_review_git(root, &["show", object.as_str(), "--"])?;
    // A failed read is only "absent" when the commit's tree has no such entry; otherwise the blob
    // is unavailable (an offline partial clone), which must neither pass as absent nor be memoized.
    if !output.status.success() && commit_tree_lists_path(root, commit, path) != Some(false) {
        return Err(format!(
            "scoped-review Git object `{object}` is listed but could not be read{}",
            partial_clone_download_refusal(root)
                .map(|refusal| format!(": {refusal}"))
                .unwrap_or_default()
        ));
    }
    let result = output.status.success().then_some(output.stdout);
    remember_immutable_file(root, commit, path, &result);
    update_read_scope(root, |scope| {
        if scope.scoped_review_files.len() < MAX_CHANGE_READ_CACHE_ENTRIES {
            scope.scoped_review_files.insert(key, result.clone());
        }
    });
    Ok(result)
}

fn scoped_review_git_text(root: &Path, args: &[&str]) -> Result<String, String> {
    let key: Vec<String> = args.iter().map(|argument| (*argument).to_string()).collect();
    if let Some(cached) = read_scope_value(root, |scope| scope.scoped_review_texts.get(&key).cloned()) {
        return cached;
    }
    if let Some(cached) = memoized_immutable_text(root, args) {
        return cached;
    }
    // In a partial clone, what this read needs is downloaded first, once (REQ-change-172).
    ensure_partial_clone_objects(root);
    let output = run_scoped_review_git(root, args)?;
    let result = if !output.status.success() {
        Err(format!(
            "scoped-review Git query failed: git {}{}",
            args.join(" "),
            partial_clone_download_refusal(root)
                .map(|refusal| format!(": {refusal}"))
                .unwrap_or_default()
        ))
    } else {
        String::from_utf8(output.stdout)
            .map(|value| value.trim().to_string())
            .map_err(|_| "scoped-review Git query returned non-UTF-8 output".to_string())
    };
    remember_immutable_text(root, args, &result);
    update_read_scope(root, |scope| {
        if scope.scoped_review_texts.len() < MAX_CHANGE_READ_CACHE_ENTRIES {
            scope.scoped_review_texts.insert(key, result.clone());
        }
    });
    result
}

/// Classifies the history half of scoped-review currency.
///
/// This used to be `review_commit_is_current_checked`, a `Result<(), String>` whose two
/// callers both discarded the reason with `.is_ok()`. Every failure therefore read as the
/// same thing, and #743 is the bill for that: a squash-rewritten anchor and a descendant
/// that genuinely touched a forbidden path became one indistinguishable `false`.
fn review_commit_currency(
    root: &Path,
    record: &ChangeRecord,
    review: &ScopedReviewRecord,
) -> ScopedReviewCurrency {
    let head = match scoped_review_git_text(root, &["rev-parse", "--verify", "HEAD^{commit}"]) {
        Ok(head) => head,
        Err(_) => {
            return ScopedReviewCurrency::Unavailable("HEAD does not resolve to a commit".into());
        }
    };
    if review.implementation_commit == head {
        return ScopedReviewCurrency::Current;
    }
    // Availability is settled BEFORE violation, and this is the line #694 turns on. A squash
    // rewrites `review.implementation_commit`, so `implementation_commit..HEAD` is not a range
    // and the walk below never runs at all. Reporting that as a pass is what #743 fixes;
    // reporting it as a violation would be the same lie with the sign flipped.
    if !is_canonical_commit_id(&review.implementation_commit) {
        return ScopedReviewCurrency::Unavailable(
            "scoped review implementation commit is not a full commit id".into(),
        );
    }
    let ancestor = match run_scoped_review_git(
        root,
        &[
            "merge-base",
            "--is-ancestor",
            &review.implementation_commit,
            &head,
        ],
    ) {
        Ok(output) => output.status.success(),
        Err(error) => {
            return ScopedReviewCurrency::Unavailable(format!(
                "the reviewed commit could not be compared with HEAD ({error})"
            ));
        }
    };
    if !ancestor {
        let short = review
            .implementation_commit
            .get(..8)
            .unwrap_or(review.implementation_commit.as_str());
        return ScopedReviewCurrency::Unavailable(format!(
            "the reviewed commit {short} is no longer reachable from HEAD (squash merge, rebase, amend, or force-push rewrote it), so the scoped-review descendant check could not run"
        ));
    }
    match review_commit_walk(root, record, review, &head) {
        Ok(None) => ScopedReviewCurrency::Current,
        Ok(Some(violation)) => ScopedReviewCurrency::Stale(violation),
        Err(reason) => ScopedReviewCurrency::Unavailable(reason),
    }
}

/// Walks every commit between the review and HEAD, proving that nothing changed except this
/// change's own lifecycle records and the paths the verification staleness check ignores
/// (REQ-cmd-change-050): both checks read the one shared ignore-set through
/// `validated_verification_ignored_paths`, never a copy of it.
///
/// The three-way return is the whole point. `Ok(None)`: the walk ran and found nothing
/// forbidden. `Ok(Some(reason))`: the walk ran and caught a forbidden change — a decided
/// violation. `Err(reason)`: the walk could not run, so it proved nothing either way.
fn review_commit_walk(
    root: &Path,
    record: &ChangeRecord,
    review: &ScopedReviewRecord,
    head: &str,
) -> Result<Option<String>, String> {
    let range = format!("{}..{head}", review.implementation_commit);
    let limits = lifecycle_validation_limits();
    let max_count = format!("--max-count={}", limits.scoped_review_max_descendants + 1);
    let commits = scoped_review_git_text(root, &["rev-list", "--reverse", &max_count, &range])
        .map_err(|_| "the scoped-review descendants could not be enumerated".to_string())?;
    if commits.lines().filter(|line| !line.is_empty()).count()
        > limits.scoped_review_max_descendants
    {
        return Err(format!(
            "the scoped-review descendant history exceeds the deterministic {}-commit bound, so the walk was not run",
            limits.scoped_review_max_descendants
        ));
    }
    let allowed_prefix = git_repo_relative_path(root, &format!("{CHANGES_PATH}/{}/", record.id))?;
    // REQ-cmd-change-050: the review staleness check ignores the same path set the
    // verification staleness check ignores. Both read the one validated list through
    // `validated_verification_ignored_paths` — never a second copy of it. Git names a
    // descendant's paths from the repository root, so the project's entries carry the
    // same repository prefix as `allowed_prefix`.
    let ignored = validated_verification_ignored_paths(root)?
        .iter()
        .map(|entry| git_repo_relative_path(root, entry))
        .collect::<Result<Vec<_>, _>>()?;
    for descendant in commits.lines().filter(|line| !line.is_empty()) {
        let parents =
            scoped_review_git_text(root, &["rev-list", "--parents", "-n", "1", descendant])
                .map_err(|_| {
                    format!("the parents of review descendant {descendant} could not be loaded")
                })?;
        let fields: Vec<&str> = parents.split_whitespace().collect();
        if fields.first().copied() != Some(descendant) || fields.len() < 2 {
            return Err(format!(
                "review descendant {descendant} has ambiguous parent history, so the walk could not continue"
            ));
        }
        if fields.len() - 1 > limits.scoped_review_max_parents {
            return Err(format!(
                "review descendant {descendant} exceeds the deterministic {}-parent bound, so the walk was not run",
                limits.scoped_review_max_parents
            ));
        }
        for parent in &fields[1..] {
            let output = run_scoped_review_git(
                root,
                &[
                    "diff-tree",
                    "--no-commit-id",
                    "--name-only",
                    "--no-renames",
                    "-z",
                    "-r",
                    parent,
                    descendant,
                ],
            )?;
            if !output.status.success() {
                return Err(format!(
                    "review descendant {descendant} could not be inspected"
                ));
            }
            for raw_path in output
                .stdout
                .split(|byte| *byte == 0)
                .filter(|path| !path.is_empty())
            {
                // The ignore filter runs on the raw bytes before the decode, so a
                // descendant that touches only a non-UTF-8-named file under an
                // ignored prefix cannot make the walk Unavailable (codex P2 on
                // #1197). The validated entries are UTF-8, so for every decodable
                // path the byte test and the string test agree; the non-UTF-8 error
                // stays for paths that are not ignored.
                if git_path_bytes_are_verification_ignored(raw_path, &ignored) {
                    continue;
                }
                let path = std::str::from_utf8(raw_path).map_err(|_| {
                    "a review descendant contains a non-UTF-8 path, so the walk could not continue"
                        .to_string()
                })?;
                let Some(relative) = path.strip_prefix(&allowed_prefix) else {
                    return Ok(Some(format!(
                        "commit {descendant} changed `{path}`, which is outside this change's own lifecycle records"
                    )));
                };
                if !matches!(
                    relative,
                    SCOPED_REVIEW_FILE
                        | SCOPED_REVIEW_ATTEMPTS_FILE
                        | "state.json"
                        | "verification.json"
                        | "verification-attempts.json"
                ) {
                    return Ok(Some(format!(
                        "commit {descendant} changed `{path}`, which is outside this change's own lifecycle records"
                    )));
                }
            }
        }
    }
    Ok(None)
}

fn validate_verification_for_commit_binding(
    root: &Path,
    record: &ChangeRecord,
    verification: &VerificationRecord,
    require_full_history: bool,
) -> Result<(), String> {
    if require_full_history {
        verification_is_current_checked(root, record, verification)?;
    } else {
        if !verification.passed {
            return Err("latest verification evidence failed".into());
        }
        if !definition_digest_matches(root, record, &verification.contract_digest)? {
            return Err("verification contract digest is stale".into());
        }
        validate_verification_execution_digest(root, record, verification)?;
        if verification.workspace_digest != project_input_digest(root)? {
            return Err("verification project-input digest is stale".into());
        }
    }
    // Commit identity and ancestry are deliberately not checked here. `verification.commit`
    // remains recorded as an informational correlation key — it is what `attest` keys its
    // signed records to — but binding evidence to a commit, and requiring that commit to be
    // an ancestor of the implementation, is a history-trust question rather than a content
    // one. It is also what made squash-merged changes permanently unfinalizable: the squash
    // discards the recorded commit, so the ancestry check could never pass again.
    //
    Ok(())
}

fn path_is_under_specsync(path: &str) -> bool {
    let path = path.trim_start_matches("./");
    path == ".specsync" || path.starts_with(".specsync/")
}

fn verification_commit_lacks_work_error(id: &str, commit: &str) -> String {
    format!(
        "verification commit {commit} does not contain the change's work; run `specsync change check {id} --commit`"
    )
}

/// Paths whose current contents must be present on the recorded verification
/// commit: the change's `affected_paths`, and any canonical specs it
/// materialized. `.specsync/` is excluded (REQ-change-157, invariant 42).
fn work_paths_for_verification_commit(
    root: &Path,
    record: &ChangeRecord,
) -> Result<Vec<String>, String> {
    let mut paths = BTreeSet::new();
    for path in &record.affected_paths {
        if !path_is_under_specsync(path) {
            paths.insert(path.clone());
        }
    }
    if !record.affected_specs.is_empty() {
        let specs_dir = crate::config::load_config(root).specs_dir;
        for module in &record.affected_specs {
            let (spec, requirements) = canonical_module_paths(root, &specs_dir, module)?;
            let fragment = history_fragment_path(&spec, &record.id);
            for canonical in [spec, requirements, fragment] {
                let relative = portable_project_path(root, &canonical);
                if !path_is_under_specsync(&relative) {
                    paths.insert(relative);
                }
            }
        }
    }
    Ok(paths.into_iter().collect())
}

/// Whether the recorded verification commit contains the change's work
/// (REQ-change-157). Used by review, finalize, and ship-status.
pub(crate) fn recorded_verification_commit_contains_change_work(
    root: &Path,
    record: &ChangeRecord,
) -> Result<(), String> {
    let verification = load_verification(root, record)?;
    ensure_verification_commit_contains_change_work(root, record, &verification)
}

/// Refuse review and ship when the recorded verification commit does not
/// contain the change's work (REQ-change-157). Uncommitted `.specsync/`
/// evidence alone does not trigger this.
fn ensure_verification_commit_contains_change_work(
    root: &Path,
    record: &ChangeRecord,
    verification: &VerificationRecord,
) -> Result<(), String> {
    // Bare `change check` records HEAD when the project is a Git repository, which
    // is the #535 case this gate exists to catch. A record with no commit (a
    // non-Git fixture, or evidence that predates the field) has nothing to
    // compare, and the other finalize/review gates still apply.
    let Some(commit) = verification
        .commit
        .as_deref()
        .filter(|commit| !commit.is_empty())
    else {
        return Ok(());
    };
    // A commit identity read from a change record reaches Git only as a full commit id, and
    // only after `--end-of-options`, so a value shaped like an option or a ref name is never
    // parsed as one (REQ-change-013, #1052).
    if !is_canonical_commit_id(commit) {
        return Err(format!(
            "verification commit `{commit}` is not a full commit id; run `specsync change check {} --commit`",
            record.id
        ));
    }
    let paths = work_paths_for_verification_commit(root, record)?;
    if paths.is_empty() {
        return Ok(());
    }
    let mut args = vec!["diff", "--quiet", "--end-of-options", commit, "--"];
    args.extend(paths.iter().map(String::as_str));
    let status = crate::git_utils::status_without_inherited_output(
        Command::new("git").args(&args).current_dir(root),
    )
    .map_err(|error| {
        format!("failed to compare the verification commit to the working tree: {error}")
    })?;
    if status.code() == Some(1) {
        return Err(verification_commit_lacks_work_error(&record.id, commit));
    }
    if !status.success() {
        return Err(format!(
            "failed to compare verification commit {commit} to the working tree"
        ));
    }
    // `git diff` does not see an untracked file, so a new file anywhere under an affected
    // path — a file named directly or one inside a directory scope — is work the
    // verification commit cannot contain. `.specsync/` evidence is exempt (invariant 42).
    let mut untracked_args = vec!["ls-files", "--others", "--exclude-standard", "-z", "--"];
    untracked_args.extend(paths.iter().map(String::as_str));
    let output = run_git_bounded(root, &untracked_args, None, MAX_CHANGE_ARTIFACT_BYTES as usize)
        .map_err(|error| format!("failed to list untracked files in the change's scope: {error}"))?;
    if !output.status.success() {
        return Err("failed to list untracked files in the change's scope".into());
    }
    let untracked: Vec<String> = nul_terminated_git_paths(&output.stdout, "untracked file list")?
        .into_iter()
        .filter(|path| !path_is_under_specsync(path))
        .collect();
    if !untracked.is_empty() {
        // `change check --commit` commits tracked edits but never an untracked file, so the
        // recovery names the `git add` that has to come first.
        let mut listed: Vec<&str> = untracked.iter().take(10).map(String::as_str).collect();
        if untracked.len() > listed.len() {
            listed.push("…");
        }
        return Err(format!(
            "verification commit {commit} does not contain the change's work: untracked file(s) in its affected paths: {}; `git add` the ones that belong to this delivery (move, delete, or .gitignore the rest), then run `specsync change check {} --commit`",
            listed.join(", "),
            record.id
        ));
    }
    // A file staged after the commit but absent from it is still missing work. `git show
    // <commit>:<path>` names a repository-relative path, which is not always the
    // project-relative affected path (REQ-change-128).
    for path in &record.affected_paths {
        if path_is_under_specsync(path) {
            continue;
        }
        if root.join(path).is_file() {
            let git_path = git_repo_relative_path(root, path)?;
            if git_file_at_commit(root, commit, &git_path)?.is_none() {
                return Err(verification_commit_lacks_work_error(&record.id, commit));
            }
        }
    }
    Ok(())
}

fn validate_verification_execution_digest(
    root: &Path,
    record: &ChangeRecord,
    verification: &VerificationRecord,
) -> Result<(), String> {
    if record.workflow_version < 2 {
        return Ok(());
    }
    let expected = execution_digest(root, record)?;
    match verification.execution_digest.as_deref() {
        Some(actual) if actual == expected => Ok(()),
        Some(_) => Err("verification execution/evidence digest is stale".into()),
        None => Err("verification execution/evidence digest is missing".into()),
    }
}

pub fn record_scoped_review(
    root: &Path,
    id: &str,
    reviewer: String,
) -> Result<ScopedReviewRecord, String> {
    record_scoped_review_with_verdict(root, id, reviewer, ScopedReviewVerdict::Pass)
}

/// `--reviewer=<claim>` as one shell word. Attached with `=` so a claim that starts with `-`
/// still parses as the value; the claim's alphabet allows a space but no quote, so single quotes
/// are enough.
fn reviewer_argument(reviewer: &str) -> String {
    if reviewer.contains(' ') {
        format!("--reviewer='{reviewer}'")
    } else {
        format!("--reviewer={reviewer}")
    }
}

pub fn record_scoped_review_with_verdict(
    root: &Path,
    id: &str,
    reviewer: String,
    verdict: ScopedReviewVerdict,
) -> Result<ScopedReviewRecord, String> {
    record_scoped_review_with_relay(root, id, reviewer, verdict, None)
}

/// Record a scoped review carrying an optional relayed decision (#633, SHIP-2.e). The relay must
/// name the validated reviewer claim as the one who decided.
pub fn record_scoped_review_with_relay(
    root: &Path,
    id: &str,
    reviewer: String,
    verdict: ScopedReviewVerdict,
    relayed_by: Option<RelayedDecision>,
) -> Result<ScopedReviewRecord, String> {
    if relayed_by.is_some() {
        ensure_relay_names_the_decider(
            relayed_by.as_ref(),
            validate_scoped_reviewer_claim(&reviewer)?,
            "--reviewer",
        )?;
    }
    let _lock = acquire_project_lock(root)?;
    let mut record = load_change(root, id)?;
    require_state(&record, &[ChangeState::Verifying], "record scoped review")?;
    ensure_change_clear_of_verification_ignored(root, &record)?;
    // Refused before anything is written, so the change stays `verifying` (REQ-change-129).
    // After the configuration refusal, in the order finalize and status use.
    if let Some(upstream) = upstream_archive_of(root, &record) {
        return Err(upstream_archive_message(&record.id, &upstream));
    }
    ensure_definition_approval_valid(root, &record)?;
    let verification = load_verification(root, &record)?;
    let reviewer = validate_scoped_reviewer_claim(&reviewer)?;
    // Checkbox state is outside every digest a review binds, so a task reopened after a passing
    // check is invisible to currency and must be asked here (REQ-change-131). Only a passing
    // verdict is refused: recording that unfinished work fails review stays possible.
    if verdict == ScopedReviewVerdict::Pass {
        ensure_tasks_complete(
            root,
            &record,
            &format!(
                "specsync change review {} {}",
                record.id,
                reviewer_argument(reviewer)
            ),
        )?;
        // A passing review is the last human step before `change ship`, and the Archive check
        // names `change ship` for a change with a passing review at HEAD. That check runs with
        // no SpecSync binary and cannot prove ownership itself, so a pass must not certify a
        // change finalize would refuse for production source no declared module owns (#1002).
        // Recording that such a change fails review stays possible.
        if let Some((blocker, recovery)) = ownership_preflight_blocker(root, &record)? {
            return Err(format!(
                "scoped review cannot pass: {blocker}. Recovery: {recovery}"
            ));
        }
    }
    let current_commit = git_output(root, &["rev-parse", "HEAD"])
        .ok_or_else(|| "scoped review requires a committed implementation".to_string())?;
    validate_verification_for_commit_binding(root, &record, &verification, true).map_err(|error| {
        format!("scoped review cannot bind stale verification ({error}); run `specsync change check` first")
    })?;
    ensure_verification_commit_contains_change_work(root, &record, &verification)?;
    let attempts_path = scoped_review_attempts_path(root, &record);
    let previous_review = attempts_path
        .exists()
        .then(|| load_scoped_review(root, &record))
        .transpose()?;
    let mut attempts = if attempts_path.exists() {
        serde_json::from_str::<ScopedReviewAttemptLedger>(
            &crate::util::read_project_string(root, &attempts_path, crate::util::MAX_STATE_FILE_BYTES)
                .map_err(|error| format!("failed to read scoped review history: {error}"))?,
        )
        .map_err(|error| format!("invalid scoped review attempt history: {error}"))?
    } else {
        ScopedReviewAttemptLedger::default()
    };
    if attempts.schema_version != 1 {
        return Err("scoped review attempt history has an unsupported schema".into());
    }
    let contract_digest = definition_digest(root, &record)?;
    let execution_digest = execution_digest(root, &record)?;
    let workspace_digest = verification.workspace_digest.clone();
    let implementation_commit = previous_review
        .filter(|previous| {
            previous.schema_version == 2
                && previous.change_id == record.id
                && previous.contract_digest == contract_digest
                && previous.execution_digest.as_deref() == Some(execution_digest.as_str())
                && previous.workspace_digest == workspace_digest
                && review_commit_is_current(root, &record, previous)
        })
        .map(|previous| previous.implementation_commit)
        .unwrap_or(current_commit);
    let review = ScopedReviewRecord {
        schema_version: 2,
        change_id: record.id.clone(),
        reviewer: reviewer.to_string(),
        provenance: ScopedReviewProvenanceV1 {
            schema_version: 1,
            provider: ScopedReviewProvenanceProvider::GithubActionsCheck,
            required_check: SCOPED_REVIEW_REQUIRED_CHECK.into(),
        },
        verdict,
        implementation_commit,
        contract_digest,
        execution_digest: Some(execution_digest),
        workspace_digest,
        timestamp: now(),
        relayed_by,
    };
    attempts.reviews.push(review.clone());
    let mut prepared = Vec::with_capacity(3);
    // A workflow-v2 change is raised to the relay-gated version, with `state.json` first in the
    // same write as the review, so the relay never lands on a change SpecSync 6.2.0 would rewrite
    // and strip (REQ-change-158). No digest reads the version, so the verification this review
    // binds stays current. A workflow-v1 change keeps its version and says so below.
    let relayed_on_workflow_v1 = review.relayed_by.is_some() && record.workflow_version < 2;
    if review.relayed_by.is_some() && raise_for_relayed_decision(&mut record) {
        let state_path = change_dir(root, &record.id).join("state.json");
        let state = json_content_keeping_unknown_members(root, &state_path, &record)?;
        prepared.push((state_path, state));
    }
    prepared.push((scoped_review_path(root, &record), json_content(&review)?));
    prepared.push(
        json_content_keeping_unknown_members(root, &attempts_path, &attempts)
            .map(|content| (attempts_path, content))?,
    );
    write_prepared_files(root, &prepared)?;
    if relayed_on_workflow_v1 {
        eprintln!("{}", ungated_relay_note(&record.id));
    }
    Ok(review)
}

pub fn accept_change(
    root: &Path,
    id: &str,
    actor: Option<String>,
    note: Option<String>,
) -> Result<ChangeRecord, String> {
    accept_change_with_gate(root, id, actor, note, "acceptance", false, false)
}

fn accept_change_with_gate(
    root: &Path,
    id: &str,
    actor: Option<String>,
    note: Option<String>,
    gate: &str,
    allow_verified_tree_adoption: bool,
    require_scoped_review: bool,
) -> Result<ChangeRecord, String> {
    let _lock = acquire_project_lock(root)?;
    let mut record = load_change(root, id)?;
    require_state(&record, &[ChangeState::Verifying], "accept the change")?;
    ensure_change_clear_of_verification_ignored(root, &record)?;
    ensure_definition_approval_valid(root, &record)?;
    ensure_no_orphaned_applied_text(root, &record)?;
    let mut verification = load_verification(root, &record)?;
    // Name a missing requirement before the workspace digest can report the same edit as
    // generic staleness (REQ-change-169).
    ensure_no_lost_requirements_recording_refusal(root, &record)?;
    let current_commit = git_output(root, &["rev-parse", "HEAD"]);
    validate_verification_for_commit_binding(root, &record, &verification, require_scoped_review)
        .map_err(|error| format!("cannot accept stale verification: {error}"))?;
    let mut verification_adopted = false;
    if verification.commit != current_commit {
        if allow_verified_tree_adoption && current_commit.is_some() {
            verification.commit = current_commit.clone();
            verification_adopted = true;
        } else {
            return Err(
                "verification is stale because HEAD changed; run `specsync change check` again"
                    .into(),
            );
        }
    }
    if require_scoped_review {
        let review = load_scoped_review(root, &record)?;
        if !scoped_review_is_current(root, &record, &review) {
            return Err(
                "independent scoped review is stale; open or update the PR so `SpecSync scoped review` can run"
                    .into(),
            );
        }
    }
    // REQ-change-166 (#428): finalize archives only approvals that Git history holds. Asked after
    // the review, the more basic refusal, and before anything below writes.
    if gate == "finalization" {
        approvals_ledger_held_by_history(root, &record)?;
    }
    ensure_dependencies_satisfied(root, &record)?;
    ensure_no_delta_conflicts(root, &record)?;
    validate_delta_files(root, &record)?;
    refuse_change_log_delta_items(root, &record)?;
    // Acceptance is the second place deltas reach the canonical spec (`prepare_delta_application`
    // below, when `check` never materialized them), so it gets the same refusal.
    ensure_approved_delta_bodies_unchanged(root, &record)?;
    // And for the same reason a body approved over canonical text that has since moved is
    // refused here, before `prepare_pending_delta_application` could write it over (#843).
    ensure_approved_delta_bases_current(root, &record)?;
    ensure_normative_text_kept(root, &record, None)?;
    let records = list_changes_checked(root)?;
    // Same as verification: acceptance reports only failures, and the project
    // surfaces report every suppression this gate applied.
    if let Some(errors) = validate_effective_contracts(root, &records).error_text() {
        return Err(errors);
    }
    ensure_reopened_definition_unchanged(root, &record)?;
    // Same question as `materialize_change_deltas`, for the same reason (#741): the flag says
    // materialization ran, not that it ran for this delta content. An empty result is exactly
    // what an already-current tree produces, so acceptance still writes nothing when there is
    // nothing outstanding.
    let mut prepared = prepare_pending_delta_application(root, &record)?.files;
    let manifest = acceptance_manifest(root, &record, &prepared)?;
    let succession = build_semantic_succession_evidence(root, &record, &manifest)?;
    verification.acceptance_input_digest = Some(acceptance_manifest_digest(&manifest)?);
    verification.acceptance_manifest = Some(manifest);
    verification.semantic_succession = (!succession.tuples.is_empty()).then_some(succession);
    let closing_digest = closing_digest(&record, &verification);
    let mut ledger = load_approvals(root, &record)?;
    if gate == "finalization" {
        if actor.is_some() || note.is_some() {
            return Err(
                "automatic finalization does not accept a second approval actor or note".into(),
            );
        }
        // Persist a terminal ledger entry so reopen can supersede the closing digest after
        // archive-only tips or interrupted finalizations. Gate "finalization" is terminal.
        ledger.approvals.push(ApprovalRecord {
            gate: "finalization".into(),
            actor: FINALIZATION_APPROVAL_ACTOR.into(),
            timestamp: now(),
            digest: closing_digest.clone(),
            note: Some(FINALIZATION_APPROVAL_NOTE.into()),
            definition_pair: None,
            approved_scope: None,
            scope_migration: None,
            approved_delta_digests: None,
            approved_delta_bases: None,
            relayed_by: None,
        });
        let approvals_path = change_dir(root, &record.id).join("approvals.json");
        let approvals = json_content_keeping_unknown_members(root, &approvals_path, &ledger)?;
        prepared.push((approvals_path, approvals));
    } else {
        let actor = resolve_actor(root, actor)?;
        let stable_definition_digest = definition_digest(root, &record)?;
        let definition_is_stable = effective_definition_approval(root, &record, &ledger)?.digest
            == stable_definition_digest;
        if !definition_is_stable {
            ledger.approvals.push(ApprovalRecord {
                gate: "definition".into(),
                actor: actor.clone(),
                timestamp: now(),
                digest: stable_definition_digest,
                note: Some(ACCEPTANCE_NORMALIZING_DEFINITION_NOTE.into()),
                definition_pair: None,
                approved_scope: None,
                scope_migration: None,
                // This is a definition gate, so it carries the delta binding forward rather than
                // dropping it. The bodies it names were already checked against the superseded
                // approval earlier in this same call, so it can only record verified wording.
                approved_delta_digests: Some(delta_body_digests(root, &record)?),
                // The canonical bases the superseded approval was granted against travel with
                // it: by acceptance the deltas are applied, so re-reading the tree here would
                // record this change's own text as its base and forget what it replaced (#843).
                approved_delta_bases: effective_definition_approval(root, &record, &ledger)?
                    .approved_delta_bases
                    .clone(),
                // Recorded by whoever runs this acceptance, not relayed from the original approver.
                relayed_by: None,
            });
        }
        ledger.approvals.push(ApprovalRecord {
            gate: gate.into(),
            actor,
            timestamp: now(),
            digest: closing_digest.clone(),
            note,
            definition_pair: None,
            approved_scope: None,
            scope_migration: None,
            approved_delta_digests: None,
            approved_delta_bases: None,
            relayed_by: None,
        });
        let approvals_path = change_dir(root, &record.id).join("approvals.json");
        let approvals = json_content_keeping_unknown_members(root, &approvals_path, &ledger)?;
        prepared.push((approvals_path, approvals));
    }
    prepared.push((
        change_dir(root, &record.id).join("verification.json"),
        json_content(&verification)?,
    ));
    // Always append the acceptance-bound verification so reopen can recover when the tip
    // verification.json is later rewritten without the signed acceptance fields.
    {
        let attempts_path = change_dir(root, &record.id).join("verification-attempts.json");
        let mut attempts = if attempts_path.exists() {
            let history: VerificationAttemptLedger = serde_json::from_str(
                &crate::util::read_project_string(root, &attempts_path, crate::util::MAX_STATE_FILE_BYTES)
                    .map_err(|error| format!("failed to read verification attempts: {error}"))?,
            )
            .map_err(|error| format!("invalid verification attempt history: {error}"))?;
            if history.schema_version != 1 {
                return Err(format!(
                    "unsupported verification attempt history schema version {}",
                    history.schema_version
                ));
            }
            history
        } else {
            VerificationAttemptLedger {
                schema_version: 1,
                attempts: Vec::new(),
            }
        };
        // Missing and empty are the same evidence: nothing recorded the
        // implementation commit. Deleting the ledger used to skip the guard
        // that emptying it tripped (#656). A ledger holding only refusals
        // (#847) has no recorded attempt either — refusals are not evidence
        // the implementation commit was ever verified.
        if verification_adopted
            && attempts
                .attempts
                .iter()
                .all(|attempt| attempt.refusal.is_some())
        {
            return Err(
                "verification attempt history cannot adopt the implementation commit".into(),
            );
        }
        attempts.attempts.push(verification.clone());
        let attempts = json_content_keeping_unknown_members(root, &attempts_path, &attempts)?;
        prepared.push((attempts_path, attempts));
    }
    if gate == "finalization" {
        let review = load_scoped_review(root, &record)?;
        let implementation_commit = current_commit
            .clone()
            .ok_or_else(|| "finalization requires a committed implementation".to_string())?;
        let implementation_tree = git_output(
            root,
            &[
                "rev-parse",
                "--verify",
                &format!("{implementation_commit}^{{tree}}"),
            ],
        )
        .ok_or_else(|| "finalization requires a committed implementation tree".to_string())?;
        let review_digest = scoped_review_digest(&review)?;
        let mut finalization = FinalizationRecord {
            schema_version: 2,
            change_id: record.id.clone(),
            implementation_commit,
            implementation_tree,
            contract_digest: verification.contract_digest.clone(),
            workspace_digest: verification.workspace_digest.clone(),
            closing_digest,
            review_digest,
            finalization_digest: String::new(),
            timestamp: now(),
        };
        finalization.finalization_digest = finalization_digest(&finalization);
        prepared.push((
            change_dir(root, &record.id).join("finalization.json"),
            json_content(&finalization)?,
        ));
    }
    record.state = ChangeState::Accepted;
    record.canonical_applied = true;
    record.updated_at = now();
    let state_path = change_dir(root, &record.id).join("state.json");
    let state = json_content_keeping_unknown_members(root, 
        &state_path,
        relay_gated_record(root, &change_dir(root, &record.id), &record).as_ref(),
    )?;
    prepared.push((state_path, state));
    prepared.push((
        change_dir(root, &record.id).join("change.md"),
        change_markdown_content(&record),
    ));
    write_prepared_files(root, &prepared)?;
    Ok(record)
}

/// Whether `change finalize` would resume this accepted change: the checks it makes before it
/// resumes an interrupted finalization, without writing (#933). Open tasks are asked apart, as
/// ship-status and `change ship` already do.
pub(crate) fn finalization_would_resume(root: &Path, record: &ChangeRecord) -> Result<(), String> {
    require_state(record, &[ChangeState::Accepted], "resume the finalization")?;
    if let Some(upstream) = upstream_archive_of(root, record) {
        return Err(upstream_archive_message(&record.id, &upstream));
    }
    if record.workflow_version < 2 {
        return Err(format!("{} uses the legacy workflow", record.id));
    }
    if !record.canonical_applied {
        return Err("canonical deltas are not materialized".into());
    }
    let verification = load_verification(root, record)?;
    validate_finalization_evidence(root, record, &verification)
        .map(|_| ())
        .map_err(|error| format!("cannot resume interrupted same-PR finalization: {error}"))
}

#[cfg(test)]
thread_local! {
    static STOP_FINALIZE_AFTER_ACCEPTANCE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Test-only: `finalize_change`, stopped after acceptance and before the archive move, as an
/// interrupted finalization leaves the change (#933).
#[cfg(test)]
pub(crate) fn finalize_change_stopping_after_acceptance(
    root: &Path,
    id: &str,
) -> Result<PathBuf, String> {
    STOP_FINALIZE_AFTER_ACCEPTANCE.with(|stop| stop.set(true));
    let result = finalize_change(root, id);
    STOP_FINALIZE_AFTER_ACCEPTANCE.with(|stop| stop.set(false));
    result
}

pub fn finalize_change(root: &Path, id: &str) -> Result<PathBuf, String> {
    let _history_cache = begin_history_cache_scope(root);
    // Recover a process-interrupted archive transaction before inspecting the
    // state that determines whether finalization can resume.
    let preflight_lock = acquire_project_lock(root)?;
    let record = load_change(root, id)?;
    ensure_change_clear_of_verification_ignored(root, &record)?;
    require_state(
        &record,
        &[ChangeState::Verifying, ChangeState::Accepted],
        "finalize the change",
    )?;
    // Named before the trusted-transition preflight, which would refuse with "found 0".
    if let Some(upstream) = upstream_archive_of(root, &record) {
        return Err(upstream_archive_message(&record.id, &upstream));
    }
    // A missing approvals ledger is named before any read of it can fail with a bare error.
    let ledger = change_dir(root, &record.id).join("approvals.json");
    if change_dir(root, &record.id).is_dir() && !ledger.exists() {
        approvals_ledger_held_by_history(root, &record)?;
    }
    if record.workflow_version < 2 {
        return Err(format!(
            "{} uses the legacy workflow; after reopen run `specsync change accept {} --actor <name>` then `specsync change archive {}` (do not use finalize — it would write finalization evidence without a matching acceptance closing approval)",
            record.id, record.id, record.id
        ));
    }
    if !record.canonical_applied {
        return Err(
            "canonical deltas are not materialized; run `specsync change check` before review"
                .into(),
        );
    }
    // No digest sees a task reopened after the passing check (REQ-change-131). Ask before
    // acceptance writes anything, and again when a finalization that stopped after acceptance is
    // retried while its workspace is still active: a task can be reopened in between. A
    // workspace already moved into the archive resumes; it passed this gate when it was accepted.
    if record.state == ChangeState::Verifying || change_dir(root, &record.id).is_dir() {
        ensure_tasks_complete(root, &record, &format!("specsync change finalize {}", record.id))?;
    }
    // Beside it, for the same reason: a finalization that stopped after acceptance and is retried
    // while its workspace is still active asks again whether the branch lost a canonical
    // requirement, since it can lose one in between (Codex on #1108; REQ-change-169). A first
    // finalization asks it in `accept_change_with_gate`.
    if record.state == ChangeState::Accepted && change_dir(root, &record.id).is_dir() {
        ensure_no_lost_requirements_recording_refusal(root, &record)?;
    }
    // Acceptance and archival each take this non-reentrant lock themselves.
    drop(preflight_lock);
    if record.state == ChangeState::Verifying {
        // REQ-change-157: ship and finalize refuse a verification commit that
        // lacks the change's work, before acceptance writes anything.
        let verification = load_verification(root, &record)?;
        ensure_verification_commit_contains_change_work(root, &record, &verification)?;
        accept_change_with_gate(root, id, None, None, "finalization", true, true)?;
        #[cfg(test)]
        if STOP_FINALIZE_AFTER_ACCEPTANCE.with(std::cell::Cell::get) {
            return Err(
                "test: the finalization stopped after acceptance, before the archive move".into(),
            );
        }
    } else {
        // REQ-change-166 (#428): a resumed finalization archives only approvals that Git history
        // holds; the uncommitted `finalization` approval is the accepting step's own record.
        approvals_ledger_held_by_history(root, &record)?;
        let verification = load_verification(root, &record)?;
        validate_finalization_evidence(root, &record, &verification)
            .map_err(|error| format!("cannot resume interrupted same-PR finalization: {error}"))?;
    }
    let archive = archive_change_with_options(root, id, false, true)?;
    // Archival is the only place the system COMPOUNDS rather than merely records: knowledge
    // moves from the change into the spec. Assemble the material here; the agent that just ran
    // `finalize` writes the lessons, guided by `next_action`. A bundle failure must not undo a
    // completed archival, so this is best-effort.
    let _ = write_lesson_bundle(root, &record, &archive);
    Ok(archive)
}

/// The record an archive keeps of the in-flight changes that covered its changed inputs (#657).
const PROVISIONAL_COVERAGE_FILE: &str = "coverage.json";

#[derive(Deserialize)]
struct ArchiveCoverageReceipt {
    schema_version: u32,
    change_id: String,
    covered_by: Vec<ArchiveCoverageEntry>,
}

#[derive(Deserialize)]
struct ArchiveCoverageEntry {
    path: String,
    change: String,
}

fn read_archive_coverage(
    root: &Path,
    path: &Path,
    id: &str,
) -> Result<Option<(String, ArchiveCoverageReceipt)>, String> {
    reject_symlink_components_for(root, path, "archive coverage receipt")?;
    let Some(bytes) = crate::util::read_project_file(root, path, MAX_CHANGE_ARTIFACT_BYTES)
        .map_err(|error| error.to_string())?
    else {
        return Ok(None);
    };
    let text = String::from_utf8(bytes).map_err(|error| error.to_string())?;
    let receipt: ArchiveCoverageReceipt =
        serde_json::from_str(&text).map_err(|error| error.to_string())?;
    if receipt.schema_version != 1 {
        return Err(format!("unsupported schema version {}", receipt.schema_version));
    }
    if receipt.change_id != id {
        return Err("the receipt identifies a different change".into());
    }
    if receipt.covered_by.is_empty() {
        return Err("the receipt contains no coverage entries".into());
    }
    let mut entries = BTreeSet::new();
    for entry in &receipt.covered_by {
        if entry.path.len() > MAX_ACCEPTANCE_PATH_BYTES
            || strict_portable_relative_path(&entry.path).as_deref() != Ok(entry.path.as_str())
            || validate_change_id(&entry.change).is_err()
            || entry.change == id
            || !entries.insert((&entry.path, &entry.change))
        {
            return Err("the receipt contains an invalid or repeated coverage entry".into());
        }
    }
    Ok(Some((text, receipt)))
}

/// A receipt can describe a generation only when the same bytes were committed with it.
/// A later receipt edit, package relocation, or restoration of a superseded receipt cannot
/// provide new coverage. Archives still authenticate their own terminal evidence separately.
fn validate_committed_archive_coverage(
    root: &Path,
    record: &ChangeRecord,
    path: &Path,
    content: &str,
) -> Result<(), String> {
    let relative = git_repo_relative_path(root, &portable_project_path(root, path))?;
    let literal = format!(":(top,literal){relative}");
    let head = git_output(root, &["rev-parse", "--verify", "HEAD^{commit}"])
        .ok_or("the committed archive could not be read")?;
    if !git_entry_at_commit(root, &head, &relative)?.is_some_and(|(mode, bytes)| {
        matches!(mode, 0o100644 | 0o100755) && bytes == content.as_bytes()
    }) {
        return Err("the receipt differs from the committed archive".into());
    }
    let status = run_git_bounded(
        root,
        &["status", "--porcelain=v1", "--untracked-files=all", "--", &literal],
        None,
        MAX_GIT_DIAGNOSTIC_BYTES,
    )?;
    if !status.status.success() || !status.stdout.is_empty() {
        return Err("the receipt differs from the committed archive".into());
    }

    if !history_is_fixed_by_head(root) {
        return Err("complete, unmodified Git history is required to identify the archive generation".into());
    }

    let directory = relative.strip_suffix("/coverage.json").ok_or("invalid receipt path")?;
    let approvals_path = format!("{directory}/approvals.json");
    let approvals = scoped_review_file_at_commit(root, &head, &approvals_path)?
        .ok_or("the archive's committed approval ledger is missing")?;
    let generation = relay_blind_approval_ledger_bytes(&approvals)
        .ok_or("the archive's committed approval ledger is invalid")?;
    let mut matched = false;
    for introduction in admissible_archive_introductions(root, record, &approvals)? {
        if ensure_git_ancestor(root, &introduction.commit, &head, "archive coverage introduction").is_err()
            || introduction.approvals.as_deref().and_then(relay_blind_approval_ledger_bytes).as_ref()
                != Some(&generation)
        {
            continue;
        }
        let original = format!("{}/{PROVISIONAL_COVERAGE_FILE}", introduction.directory);
        if !git_entry_at_commit(root, &introduction.commit, &original)?.is_some_and(|(mode, bytes)| {
            matches!(mode, 0o100644 | 0o100755) && bytes == content.as_bytes()
        }) {
            return Err("the receipt differs from the one committed with this archive generation".into());
        }
        matched = true;
    }
    if !matched {
        return Err("no committed archive introduction authenticates the receipt".into());
    }
    Ok(())
}

fn archive_coverage_warning(root: &Path, path: &Path, id: &str, error: &str) -> String {
    let relative = portable_project_path(root, path);
    let literal = shell_word(&format!(":(literal){relative}"));
    format!(
        "archive `{id}` has invalid coverage at `{relative}` ({error}); restore it from a known-good commit with `git restore --source <known-good-commit> -- {literal}`"
    )
}

/// What an archived change's `coverage.json` recorded, with each covering change's present state
/// (REQ-change-167). A covering change that reaches acceptance needs the explicit succession
/// evidence for the recorded input. A present invalid receipt produces a diagnostic independently
/// of the archive's authenticated evidence.
pub fn archived_provisional_coverage(
    root: &Path,
    record: &ChangeRecord,
) -> Result<Vec<ProvisionalCoverageSummary>, String> {
    archived_provisional_coverage_with_roster(root, record, None)
}

fn archived_provisional_coverage_with_roster(
    root: &Path,
    record: &ChangeRecord,
    roster: Option<&BTreeMap<String, ChangeRecord>>,
) -> Result<Vec<ProvisionalCoverageSummary>, String> {
    if record.state != ChangeState::Archived {
        return Ok(Vec::new());
    }
    let Ok(directory) = find_change_dir(root, &record.id) else {
        return Ok(Vec::new());
    };
    let path = directory.join(PROVISIONAL_COVERAGE_FILE);
    let Some((content, coverage)) = read_archive_coverage(root, &path, &record.id)
        .map_err(|error| archive_coverage_warning(root, &path, &record.id, &error))?
    else {
        return Ok(Vec::new());
    };
    validate_committed_archive_coverage(root, record, &path, &content)
        .map_err(|error| archive_coverage_warning(root, &path, &record.id, &error))?;
    // Load the signed manifest and change roster at most once per archive, and only when
    // a recorded covering change can still qualify.
    let signed = std::cell::OnceCell::new();
    let local_roster = std::cell::OnceCell::new();
    let mut memo = AcceptedInputValidationMemo::default();
    let mut is_standing = |candidate: &ChangeRecord, path: &str| {
        let terminal = matches!(candidate.state, ChangeState::Accepted | ChangeState::Archived);
        if terminal
            && !candidate.supersedes.iter().any(|edge| {
                edge.predecessor_id == record.id
                    && edge.obligations.iter().any(|item| item.path == path)
            })
        {
            return false;
        }
        let Some(manifest) = signed.get_or_init(|| resolved_acceptance_manifest(root, record).ok()) else {
            return false;
        };
        let Ok(index) = manifest.entries.binary_search_by(|entry| entry.path.as_str().cmp(path)) else {
            return false;
        };
        let expected = &manifest.entries[index];
        let mut remaining: Vec<_> = expected.owners.iter().collect();
        if !terminal {
            remaining.retain(|owner| {
                !in_flight_change_covers(root, &mut memo, candidate, record, path, owner)
            });
            if remaining.len() == expected.owners.len() {
                return false;
            }
            // A named in-flight change can cover every owner on its own. No other
            // workspace has to load successfully to establish its current approval.
            if remaining.is_empty() {
                return true;
            }
        }
        let Some(records) = roster.or_else(|| {
            local_roster.get_or_init(|| list_all_changes_structural(root).ok()).as_ref()
        }) else {
            return false;
        };
        let mut rejected = BTreeMap::new();
        let mut historical = false;
        let mut proves = |owner: &str, covering: &ChangeRecord| {
            if in_flight_change_covers(root, &mut memo, covering, record, path, owner) {
                return true;
            }
            successor_covers_input(
                root, record, records, [covering], &mut BTreeSet::new(), &mut memo, None,
                expected, owner, &mut rejected, &mut historical,
            )
        };
        // The recorded change must still cover part of the input. Other changes can cover
        // the remaining signed owners, just as they do in the active predecessor walk.
        let mut recorded_contributes = !terminal;
        let complete = remaining.into_iter().all(|owner| {
            if terminal && proves(owner, candidate) {
                recorded_contributes = true;
                return true;
            }
            records.values().any(|other| other.id != candidate.id && proves(owner, other))
        });
        recorded_contributes && complete
    };
    Ok(coverage.covered_by
        .into_iter()
        .map(|ArchiveCoverageEntry { path, change }| {
            let covering = load_change(root, &change).ok();
            let change_state = covering.as_ref().map(|record| record.state);
            let warning_reason = match covering {
                Some(candidate) => match candidate.state {
                    ChangeState::Approved | ChangeState::Implementing | ChangeState::Verifying => {
                        (!is_standing(&candidate, &path)).then(|| format!(
                            "now {} without current approved coverage for this input",
                            candidate.state.as_str()
                        ))
                    }
                    ChangeState::Accepted | ChangeState::Archived => {
                        (!is_standing(&candidate, &path)).then(|| format!(
                            "now {} without complete verified explicit succession for this input",
                            candidate.state.as_str()
                        ))
                    }
                    state => Some(format!("now {}, so no accepted change stands behind it", state.as_str())),
                },
                None => Some("no longer in the project, so no accepted change stands behind it".into()),
            };
            let warning = warning_reason.map(|reason| format!(
                "`{path}` changed after `{}` was accepted and was covered for now by `{change}`, which is {reason}; run `specsync change reopen {} --actor <name> --reason <text>`",
                record.id, record.id
            ));
            ProvisionalCoverageSummary {
                path,
                change,
                change_state,
                warning,
            }
        })
        .collect())
}

/// The later accepted changes that declare `path` under a stale owner, or whose delivery changed it: each
/// of them waits on `record` too, because archiving any change runs the preflight that finds
/// `record` stale (REQ-change-168). A later change that edits the input without declaring it is the
/// common case, since it covers nothing (the tester on #657 with #688).
fn later_changes_blocked_by(
    root: &Path,
    records: &BTreeMap<String, ChangeRecord>,
    record: &ChangeRecord,
    path: &str,
    owners: &[String],
) -> Vec<String> {
    records
        .values()
        .filter(|candidate| {
            candidate.id != record.id
                && candidate.state == ChangeState::Accepted
                && happens_after(candidate, record)
                && ((candidate.affected_specs.iter().any(|module| owners.contains(module))
                    && candidate
                        .affected_paths
                        .iter()
                        .any(|scope| path_matches_scope(path, scope)))
                    || delivery_changed_path(root, candidate, record, path))
        })
        .map(|candidate| candidate.id.clone())
        .collect()
}

/// Whether `candidate`'s delivery changed `path` after `record` was verified: a commit that
/// `candidate`'s verification reaches, and that neither its base nor `record`'s verified commit
/// reaches, touches the path.
fn delivery_changed_path(
    root: &Path,
    candidate: &ChangeRecord,
    record: &ChangeRecord,
    path: &str,
) -> bool {
    let verified = |change: &ChangeRecord| {
        load_verification(root, change)
            .ok()
            .and_then(|verification| verification.commit)
            .filter(|commit| is_canonical_commit_id(commit))
    };
    let Some(delivered) = verified(candidate) else {
        return false;
    };
    let Ok(relative) = git_repo_relative_path(root, path) else {
        return false;
    };
    let mut args = vec!["rev-list".to_string(), "--max-count=1".to_string(), delivered];
    if let Some(base) = candidate
        .base_commit
        .as_deref()
        .filter(|base| is_canonical_commit_id(base))
    {
        args.push(format!("^{base}"));
    }
    if let Some(earlier) = verified(record) {
        args.push(format!("^{earlier}"));
    }
    args.push("--".to_string());
    args.push(format!(":(top,literal){relative}"));
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    git_output_allow_empty(root, &args).is_some_and(|commits| !commits.trim().is_empty())
}

pub fn archive_change(root: &Path, id: &str) -> Result<PathBuf, String> {
    let _history_cache = begin_history_cache_scope(root);
    archive_change_with_options(root, id, false, false)
}

/// The note `change accept` gives the `definition` approval it writes when the effective
/// definition approval no longer carries the stable definition digest. Besides its closing
/// approval, it is the one record an accepting step writes (REQ-change-166).
const ACCEPTANCE_NORMALIZING_DEFINITION_NOTE: &str =
    "Normalized compatible definition evidence during explicit acceptance";

/// The approvals-ledger lists whose committed records never change (REQ-change-166).
const APPEND_ONLY_LEDGER_LISTS: [&str; 3] = ["approvals", "reopenings", "send_backs"];

/// The actor and note of the `finalization` approval a finalizing acceptance writes. The
/// approvals-ledger check exempts an uncommitted closing record only when it is that record
/// (REQ-change-166, #1120 review).
const FINALIZATION_APPROVAL_ACTOR: &str = "specsync:finalization";
const FINALIZATION_APPROVAL_NOTE: &str = "Same-PR finalization closing digest";

/// The reopening members `specsync migrate 5.0` adds to a reopening that lacked them. They may be
/// added to a committed reopening, never changed (REQ-change-166).
const MIGRATION_BACKFILLED_REOPENING_MEMBERS: [&str; 2] = [
    "stale_acceptance_input_digest",
    "current_acceptance_input_digest",
];

/// REQ-change-166 (#428): `change finalize`, `change ship` and `change archive` archive only an
/// approvals ledger that Git history holds, and `change ship-status` reports this refusal as a
/// blocker (REQ-cmd-change-committed-ledger-001). Read-only.
///
/// The ledger must be committed at `HEAD`, and the working copy must equal that version, except
/// that an `accepted` change may append the closing records its accepting step wrote and has not
/// committed. Every version committed along `HEAD`'s first-parent history must extend the one
/// committed before it (`approvals_ledger_rewrite`). A commit at which the file does not exist, as
/// an archive move leaves it, is skipped, so a change reopened out of its archive is compared with
/// the ledger it had before the move, and one deleted and created again under the same id is
/// refused unless its new ledger extends the old one. A change whose active workspace is gone,
/// because a finalization moved it into the archive before stopping, has nothing left to ask.
///
/// Each refusal names the file and the way out that fits what differs: a commit when the working
/// copy only adds records, a restore when it changes or drops one, and for a committed rewrite the
/// two ways out, because a commit already in history cannot be made to extend the one before it.
pub(crate) fn approvals_ledger_held_by_history(
    root: &Path,
    record: &ChangeRecord,
) -> Result<(), String> {
    if !change_dir(root, &record.id).is_dir() {
        return Ok(());
    }
    let working = change_dir(root, &record.id).join("approvals.json");
    approvals_ledger_held_by_history_at(root, record, &working)
}

/// `approvals_ledger_held_by_history` for the ledger at `working`: the workspace's own, or, when an
/// archive move is resumed, the moved package's, held to the history of the path the change's
/// ledger was committed at. A package found in the archive is not exempt only because it is
/// there (Codex on #1120).
fn approvals_ledger_held_by_history_at(
    root: &Path,
    record: &ChangeRecord,
    working_path: &Path,
) -> Result<(), String> {
    let display = format!("{CHANGES_PATH}/{}/approvals.json", record.id);
    let relative = git_repo_relative_path(root, &display)?;
    let working = match crate::util::read_project_bytes(root, working_path, crate::util::MAX_STATE_FILE_BYTES) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(missing_approvals_ledger_refusal(root, &display, &relative));
        }
        Err(error) => return Err(format!("failed to read `{display}`: {error}")),
    };
    let committed = |commit: &str| -> Result<Option<Vec<u8>>, String> {
        let object = format!("{commit}:{relative}");
        let output = run_git_bounded(
            root,
            &["show", object.as_str(), "--"],
            None,
            MAX_CHANGE_ARTIFACT_BYTES as usize,
        )
        .map_err(|error| format!("failed to read `{object}`: {error}; {REPAIR}"))?;
        if output.status.success() {
            return Ok(Some(output.stdout));
        }
        match commit_tree_lists_path(root, commit, &relative) {
            Some(false) => Ok(None),
            _ => Err(format!("failed to read `{object}`; {REPAIR}")),
        }
    };
    const WHY: &str = APPROVALS_LEDGER_WHY;
    // A blobless clone of a private repository (#1077) or a damaged one cannot read a version.
    const REPAIR: &str =
        "repair the repository or fetch the missing objects, then run the command again";
    let commit_it = if record.state == ChangeState::Accepted {
        format!("`git add -- {display}` and a commit")
    } else {
        check_commit_commits_the_ledger(&record.id)
    };
    // `change check --commit` does not commit an ignored file, so its way out would loop
    // (tester2 on #428): an ignored ledger is told what does work.
    let ignored = run_git_bounded(root, &["check-ignore", "-q", "--", display.as_str()], None, 1024)
        .is_ok_and(|output| output.status.success());
    let commit_it = if ignored {
        format!(
            "it is ignored by Git, so `specsync change check {} --commit` cannot commit it: a \
             change's approvals ledger must not be ignored, so remove the rule that ignores it, or \
             commit it with `git add -f -- {display}` and a commit",
            record.id
        )
    } else {
        commit_it
    };
    let Some(at_head) = committed("HEAD")? else {
        return Err(format!(
            "`{display}` is not committed at HEAD; {WHY}. Commit it with the change \
             ({commit_it}), then run the command again"
        ));
    };
    if at_head != working
        && !(record.state == ChangeState::Accepted
            && appends_only_closing_records(root, record, &at_head, &working))
    {
        let rewrite = approvals_ledger_rewrite(&at_head, &working);
        return Err(working_ledger_restore(&display, &rewrite).unwrap_or_else(|| {
            format!(
                "`{display}` adds records the version committed at HEAD does not hold; {WHY}. \
                 Commit it with the change ({commit_it}), then run the command again"
            )
        }));
    }
    let pathspec = format!(":(top,literal){relative}");
    let max_count = format!("--max-count={}", MAX_TRUSTED_HISTORY_COMMITS + 1);
    let output = run_git_bounded(
        root,
        &[
            "log",
            "--first-parent",
            "--no-renames",
            "--format=%H",
            max_count.as_str(),
            "HEAD",
            "--",
            pathspec.as_str(),
        ],
        None,
        MAX_GIT_COMMAND_OUTPUT_BYTES,
    )
    .map_err(|error| format!("failed to read the history of `{display}`: {error}; {REPAIR}"))?;
    if !output.status.success() {
        return Err(format!("failed to read the history of `{display}`; {REPAIR}"));
    }
    let history = String::from_utf8_lossy(&output.stdout);
    let mut commits: Vec<&str> = history.lines().filter(|line| !line.is_empty()).collect();
    if commits.len() > MAX_TRUSTED_HISTORY_COMMITS {
        return Err(format!(
            "the history of `{display}` exceeds the deterministic \
             {MAX_TRUSTED_HISTORY_COMMITS}-commit bound"
        ));
    }
    commits.reverse();
    let short = |commit: &str| commit[..12.min(commit.len())].to_string();
    let two_ways_out = |commit: &str, removed: Option<&str>| {
        // Taking out only the commit that created the file again would leave it deleted, so a
        // removal and its re-creation are named together (tester2 on #428).
        let commits = match removed {
            Some(removed) => format!("{} and {}", short(removed), short(commit)),
            None => short(commit),
        };
        format!(
            "a commit already in history cannot be made to extend the one before it, so take \
             {commits} out of this branch's history, or make the change again under a new id"
        )
    };
    let mut earlier: Option<(&str, Vec<u8>)> = None;
    let mut removed_in: Option<&str> = None;
    for commit in commits {
        let Some(bytes) = committed(commit)? else {
            if earlier.is_some() && removed_in.is_none() {
                removed_in = Some(commit);
            }
            continue;
        };
        // Each committed version must read as an approvals ledger, the first one too: a version
        // whose lists are not lists is no baseline to extend (Codex on #1120). Only the shape of
        // the three lists is asked, so a version an older SpecSync wrote, such as a reopening
        // without the digests `specsync migrate 5.0` adds, still reads (tester2 on #1120).
        let rewrite = if !ledger_lists_are_lists(&bytes) {
            Err(())
        } else {
            match &earlier {
                Some((_, earlier_bytes)) => approvals_ledger_rewrite(earlier_bytes, &bytes),
                None => relay_blind_approval_ledger_bytes(&bytes)
                    .map(|_| None)
                    .ok_or(()),
            }
        };
        match rewrite {
            Ok(None) => {}
            Ok(Some(why)) => {
                let (earlier_commit, _) = earlier.as_ref().expect("a rewrite needs a version");
                // The commit before the removal is the last one that held the earlier ledger.
                let removal = match removed_in {
                    Some(removed) => {
                        let parent = format!("{removed}^1");
                        let held = git_output(root, &["rev-parse", "--verify", parent.as_str()])
                            .map(|commit| format!("last held in {}, ", short(&commit)))
                            .unwrap_or_default();
                        format!(
                            " (the file was {held}removed in {} and created again)",
                            short(removed)
                        )
                    }
                    None => String::new(),
                };
                return Err(format!(
                    "`{display}` as committed in {} {why} of the version committed in {}{removal}; \
                     each committed version of the approvals ledger must extend the one before \
                     it, and {}",
                    short(commit),
                    short(earlier_commit),
                    two_ways_out(commit, removed_in)
                ));
            }
            Err(()) => {
                return Err(format!(
                    "`{display}` as committed in {} does not read as an approvals ledger; {WHY}, \
                     and {}",
                    short(commit),
                    two_ways_out(commit, None)
                ));
            }
        }
        earlier = Some((commit, bytes));
        removed_in = None;
    }
    Ok(())
}

const APPROVALS_LEDGER_WHY: &str = "a change is archived only with approvals that Git history holds";

/// The restore a working ledger needs when it changes or drops a record committed at `HEAD`, or
/// does not read as a ledger; `None` when it only adds records (REQ-change-166).
fn working_ledger_restore(display: &str, rewrite: &Result<Option<String>, ()>) -> Option<String> {
    let what = match rewrite {
        Ok(None) => return None,
        Ok(Some(why)) => format!("{why} of the version committed at HEAD"),
        Err(()) => "does not read as an approvals ledger".to_string(),
    };
    Some(format!(
        "`{display}` {what}; {APPROVALS_LEDGER_WHY}. Restore it with `git checkout HEAD -- \
         {display}`, then run the command again"
    ))
}

/// `change check --commit` does not commit a ledger whose working copy changes or drops a record
/// committed at `HEAD`: it refuses before writing anything, naming the restore finalize names
/// (#1120). A ledger that only adds records, or is not committed yet, is the commit's to make.
pub(crate) fn ensure_working_ledger_keeps_committed_records(
    root: &Path,
    record: &ChangeRecord,
) -> Result<(), String> {
    let display = format!("{CHANGES_PATH}/{}/approvals.json", record.id);
    let Ok(working) = crate::util::read_project_bytes(
        root,
        &change_dir(root, &record.id).join("approvals.json"),
        crate::util::MAX_STATE_FILE_BYTES,
    ) else {
        return Ok(());
    };
    let relative = git_repo_relative_path(root, &display)?;
    let object = format!("HEAD:{relative}");
    let Ok(output) = run_git_bounded(
        root,
        &["show", object.as_str(), "--"],
        None,
        MAX_CHANGE_ARTIFACT_BYTES as usize,
    ) else {
        return Ok(());
    };
    if !output.status.success() {
        return Ok(());
    }
    match working_ledger_restore(&display, &approvals_ledger_rewrite(&output.stdout, &working)) {
        Some(refusal) => Err(refusal),
        None => Ok(()),
    }
}

/// The way out of a ledger refusal that `change check --commit` itself takes.
fn check_commit_commits_the_ledger(id: &str) -> String {
    format!("`specsync change check {id} --commit` commits it")
}

/// Whether the way out of an `approvals_ledger_held_by_history` refusal is `change check
/// --commit`, so ship-status may keep that command as its next step. Any other way out, a restore
/// above all, comes first: `check --commit` would commit an edited ledger (#1120).
pub(crate) fn ledger_refusal_is_committed_by_check(refusal: &str, id: &str) -> bool {
    refusal.contains(&check_commit_commits_the_ledger(id))
}

/// Whether `bytes` is a JSON object whose `approvals`, `reopenings` and `send_backs` are each a
/// list when present (REQ-change-166).
fn ledger_lists_are_lists(bytes: &[u8]) -> bool {
    let Ok(serde_json::Value::Object(ledger)) = serde_json::from_slice::<serde_json::Value>(bytes)
    else {
        return false;
    };
    APPEND_ONLY_LEDGER_LISTS
        .iter()
        .all(|list| ledger.get(*list).is_none_or(serde_json::Value::is_array))
}

/// The refusal for a change whose working `approvals.json` is missing: the file, and the commit to
/// restore it from, the one that last held it (REQ-change-166, tester2 on #428).
fn missing_approvals_ledger_refusal(root: &Path, display: &str, relative: &str) -> String {
    let pathspec = format!(":(top,literal){relative}");
    // First-parent history, as the check reads it, so a merge that kept a side branch's deletion
    // names the version the first parent held (Codex on #1120).
    let last_touch = git_output(
        root,
        &["log", "-1", "--first-parent", "--format=%H", "HEAD", "--", pathspec.as_str()],
    );
    let held = last_touch.and_then(|commit| match commit_tree_lists_path(root, &commit, relative) {
        Some(true) => Some(commit),
        // The last commit that touched it removed it, so its parent last held it.
        _ => git_output(root, &["rev-parse", "--verify", &format!("{commit}^1")]),
    });
    match held {
        Some(commit) => {
            let at_head = git_output(root, &["rev-parse", "HEAD"]).is_some_and(|head| head == commit);
            let from = if at_head {
                "HEAD".to_string()
            } else {
                commit[..12.min(commit.len())].to_string()
            };
            format!(
                "`{display}` is missing; a change is archived only with approvals that Git history \
                 holds. Restore it from the commit that last held it with `git checkout {from} -- \
                 {display}`, then run the command again"
            )
        }
        None => format!(
            "`{display}` is missing and no commit holds it; a change is archived only with \
             approvals that Git history holds, so make the change again under a new id"
        ),
    }
}

/// Why `newer` does not extend `older`, as "drops `approvals[0]`" or "changes `reopenings[1]`";
/// `None` when it does; `Err` when either does not read as a ledger (REQ-change-166).
///
/// Every record of `approvals`, `reopenings` and `send_backs` in `older` must still be at its
/// position in `newer`, unchanged. Both are first read through `relay_blind_approval_ledger_bytes`,
/// the projection the #660 check compares an archived ledger with, so the `relayed_by` of every
/// approval, and of every reopening's `superseded_approval`, is not compared: `change
/// repair-relays` restores or removes it. A reopening may gain the two digest members
/// `specsync migrate 5.0` backfills. Other members of the ledger are not compared.
fn approvals_ledger_rewrite(older: &[u8], newer: &[u8]) -> Result<Option<String>, ()> {
    let (Some(older), Some(newer)) = (
        relay_blind_approval_ledger_bytes(older),
        relay_blind_approval_ledger_bytes(newer),
    ) else {
        return Err(());
    };
    for list in APPEND_ONLY_LEDGER_LISTS {
        let key = format!("\"{list}\"");
        let (Some(before), Some(after)) = (
            ledger_entries(&older, key.as_bytes()),
            ledger_entries(&newer, key.as_bytes()),
        ) else {
            return Err(());
        };
        for (index, record) in before.iter().enumerate() {
            match after.get(index) {
                None => return Ok(Some(format!("drops `{list}[{index}]`"))),
                Some(kept)
                    if kept != record
                        && !(list == "reopenings"
                            && reopening_only_gains_backfilled_digests(record, kept)) =>
                {
                    return Ok(Some(format!("changes `{list}[{index}]`")));
                }
                Some(_) => {}
            }
        }
    }
    Ok(None)
}

/// Whether `newer` is the reopening `older` plus the digest members `specsync migrate 5.0`
/// backfills where `older` lacked them (REQ-change-166). A member `older` holds must not change.
fn reopening_only_gains_backfilled_digests(older: &[u8], newer: &[u8]) -> bool {
    let (Ok(serde_json::Value::Object(older)), Ok(serde_json::Value::Object(mut newer))) = (
        serde_json::from_slice::<serde_json::Value>(older),
        serde_json::from_slice::<serde_json::Value>(newer),
    ) else {
        return false;
    };
    for member in MIGRATION_BACKFILLED_REOPENING_MEMBERS {
        if !older.contains_key(member) {
            newer.remove(member);
        }
    }
    older == newer
}

/// Whether `working` is the ledger committed at `HEAD` plus only the closing records the accepting
/// step wrote, appended after the committed approvals with nothing else changed: one
/// `finalization` approval, or an `acceptance` approval with, before it, the normalizing
/// `definition` approval `change accept` may write (REQ-change-166). Each record must be the one
/// that step writes, not only one with its gate (Codex and corvid-agent on #1120).
fn appends_only_closing_records(
    root: &Path,
    record: &ChangeRecord,
    head: &[u8],
    working: &[u8],
) -> bool {
    closing_tail(head, working).is_some_and(|tail| {
        closing_tail_gates_fit(&tail) && closing_tail_was_written_by_acceptance(root, record, &tail)
    })
}

/// `closing_tail` with the gates and notes an accepting step writes; what the rule allows by
/// shape alone, before the records are compared with what was written.
#[cfg(test)]
fn closing_tail_fits(head: &[u8], working: &[u8]) -> bool {
    closing_tail(head, working).is_some_and(|tail| closing_tail_gates_fit(&tail))
}

/// The approvals `working` appends after the ones committed at `HEAD`, when that is all it
/// changes: every committed approval unchanged at its position and every other member equal. The
/// lists are compared as written, relays included. An absent list and an empty one are the same
/// only for the ledger's own lists; any other member, a newer SpecSync's included, is compared
/// exactly (Codex on #1120).
fn closing_tail(head: &[u8], working: &[u8]) -> Option<Vec<serde_json::Value>> {
    use serde_json::Value;
    let normalized = |bytes: &[u8]| -> Option<serde_json::Map<String, Value>> {
        let Ok(Value::Object(mut ledger)) = serde_json::from_slice::<Value>(bytes) else {
            return None;
        };
        ledger.retain(|key, value| {
            !(APPEND_ONLY_LEDGER_LISTS.contains(&key.as_str())
                && matches!(value, Value::Array(items) if items.is_empty()))
        });
        Some(ledger)
    };
    let (mut head, mut working) = (normalized(head)?, normalized(working)?);
    let approvals = |ledger: &mut serde_json::Map<String, Value>| match ledger.remove("approvals")
    {
        None => Some(Vec::new()),
        Some(Value::Array(items)) => Some(items),
        Some(_) => None,
    };
    let (committed, mut written) = (approvals(&mut head)?, approvals(&mut working)?);
    if written.len() <= committed.len() {
        return None;
    }
    let tail = written.split_off(committed.len());
    (written == committed && working == head).then_some(tail)
}

fn closing_gate(approval: &serde_json::Value) -> Option<&str> {
    approval.get("gate").and_then(serde_json::Value::as_str)
}

fn closing_member<'a>(approval: &'a serde_json::Value, member: &str) -> Option<&'a str> {
    approval.get(member).and_then(serde_json::Value::as_str)
}

/// Whether a closing tail has the gates and notes an accepting step writes: one `finalization` or
/// `acceptance` approval, or the normalizing `definition` approval and then `acceptance`.
fn closing_tail_gates_fit(tail: &[serde_json::Value]) -> bool {
    match tail {
        [closing] => matches!(closing_gate(closing), Some("finalization" | "acceptance")),
        [normalizing, closing] => {
            closing_gate(normalizing) == Some("definition")
                && closing_member(normalizing, "note") == Some(ACCEPTANCE_NORMALIZING_DEFINITION_NOTE)
                && closing_gate(closing) == Some("acceptance")
        }
        _ => false,
    }
}

/// Whether each record of a closing tail is the one the accepting step wrote: the closing digest
/// it binds to the change's verification, a finalization's fixed actor and note, the stable
/// definition digest and the closer's actor on a normalizing definition approval, and no member
/// the step does not write (Codex and corvid-agent on #1120). A closer's actor and note are free.
fn closing_tail_was_written_by_acceptance(
    root: &Path,
    record: &ChangeRecord,
    tail: &[serde_json::Value],
) -> bool {
    use serde_json::Value;
    let Ok(verification) = load_verification(root, record) else {
        return false;
    };
    let closing = closing_digest(record, &verification);
    let only = |approval: &Value, members: &[&str]| {
        approval.as_object().is_some_and(|object| {
            object.get("timestamp").is_some_and(Value::is_u64)
                && object
                    .iter()
                    .all(|(key, value)| members.contains(&key.as_str()) || value.is_null())
        })
    };
    const CLOSING_MEMBERS: [&str; 5] = ["gate", "actor", "timestamp", "digest", "note"];
    let closes = |approval: &Value| {
        closing_member(approval, "digest") == Some(closing.as_str())
            && only(approval, &CLOSING_MEMBERS)
    };
    match tail {
        [last] if closing_gate(last) == Some("finalization") => {
            closes(last)
                && closing_member(last, "actor") == Some(FINALIZATION_APPROVAL_ACTOR)
                && closing_member(last, "note") == Some(FINALIZATION_APPROVAL_NOTE)
        }
        [last] => closes(last),
        [normalizing, last] => {
            let Ok(stable) = definition_digest(root, record) else {
                return false;
            };
            closing_member(normalizing, "digest") == Some(stable.as_str())
                && closing_member(normalizing, "actor") == closing_member(last, "actor")
                && only(
                    normalizing,
                    &[
                        "gate",
                        "actor",
                        "timestamp",
                        "digest",
                        "note",
                        "approved_delta_digests",
                        "approved_delta_bases",
                    ],
                )
                && closes(last)
        }
        _ => false,
    }
}

#[cfg(test)]
fn archive_change_with_finalize_failure(
    root: &Path,
    id: &str,
    force_finalize_failure: bool,
) -> Result<PathBuf, String> {
    archive_change_with_options(root, id, force_finalize_failure, false)
}

#[cfg(test)]
fn archive_change_with_same_pr_finalize_failure(root: &Path, id: &str) -> Result<PathBuf, String> {
    archive_change_with_options(root, id, true, true)
}

/// The change a bare lifecycle command acts on: the single active approved/implementing/verifying
/// record — the same states `check_change` selects.
///
/// Policy, so it lives here. The command layer had this resolution inline in one arm and not in
/// another, which is exactly how the build-stage lesson hint came to be silent for the bare
/// `change check` while the success path resolved the ID fine.
pub(crate) fn active_change_id(root: &Path) -> Option<String> {
    list_changes(root)
        .ok()?
        .records
        .into_iter()
        .find(|record| {
            // The SAME states `check_change` selects. A narrower set here is how the hint came
            // to be silent on a failing first check of an approved change: two selections of
            // "the current change" that disagree.
            matches!(
                record.state,
                ChangeState::Approved | ChangeState::Implementing | ChangeState::Verifying
            )
        })
        .map(|record| record.id)
}

/// Where a module's accumulated lessons live.
///
/// One definition of the convention, so surfacing at `new` and folding at `finalize` can never
/// disagree about which file they mean.
pub(crate) fn module_context_path(root: &Path, module: &str) -> String {
    let specs_dir = crate::config::load_config(root).specs_dir;
    if let Ok((spec, _)) = canonical_module_paths(root, &specs_dir, module)
        && let Some(directory) = spec.parent()
    {
        return portable_project_path(root, &directory.join("context.md"));
    }
    let specs_dir = specs_dir.trim_matches('/');
    format!("{specs_dir}/{module}/context.md")
}

/// The configured principles file, or the policy error when `.specsync/sdd.json` cannot be read.
///
/// `load_policy` turns a broken file into "nothing configured". An inspection command has to
/// tell those apart: a person cannot honor principles the tool has hidden.
pub(crate) fn configured_principles_file(root: &Path) -> Result<Option<String>, String> {
    Ok(load_policy_checked(root)?.and_then(|policy| policy.principles_file))
}

/// Whether the named principles file is a regular file inside the project.
///
/// `Path::join` would treat an absolute path as the whole location and would
/// follow a symlink out of the project. Approval rejects those paths, so a
/// command that reports principles must reject them too.
pub(crate) fn principles_file_is_present(root: &Path, path: &str) -> Result<bool, String> {
    Ok(safe_project_path(root, path)?.is_file())
}

/// What these modules have already learned, as substantive line counts.
///
/// Policy lives in the domain, never in the command layer: `specs/cmd_change/context.md` states
/// that rule three separate ways, and deciding what counts as a lesson IS policy. The command
/// layer renders what this returns and decides nothing.
///
/// A freshly generated scaffold must not advertise itself as knowledge. The scaffold is NOT
/// HTML comments — `specs/<module>/context.md` is generated with plain prompt bullets — so the
/// generator is asked which lines it wrote rather than this module guessing at their shape.
/// Guessing is how the copy drifts from the template it is supposed to track.
///
/// Frontmatter is stripped by its delimiters rather than by "contains a colon" — real lessons are
/// full of colons, and filtering on one would silently drop the very content this exists to
/// surface.
///
/// An unreadable context file yields no entry rather than an error: this is an authoring
/// affordance, and it must never be able to fail a lifecycle command.
pub(crate) fn accumulated_lessons(root: &Path, modules: &[String]) -> Vec<(String, usize)> {
    let mut found = Vec::new();
    for module in modules {
        let Some((relative, substantive)) = module_lesson_lines(root, module) else {
            continue;
        };
        if !substantive.is_empty() {
            found.push((relative, substantive.len()));
        }
    }
    found
}

/// `specs/<module>/<module>.3md` when the spec directory is known.
///
/// The spec itself stays `<module>.spec.md`. This file is the optional place
/// for context and lessons, and it is plain text.
fn module_layers_path(root: &Path, module: &str) -> String {
    let specs_dir = crate::config::load_config(root).specs_dir;
    if let Ok((spec, _)) = canonical_module_paths(root, &specs_dir, module)
        && let Some(directory) = spec.parent()
    {
        return portable_project_path(root, &directory.join(format!("{module}.3md")));
    }
    let specs_dir = specs_dir.trim_matches('/');
    format!("{specs_dir}/{module}/{module}.3md")
}

/// Lesson lines for one module, and the file they came from.
///
/// A `<module>.3md` file means the module has moved. The first plane in the
/// file is context. Every plane after it is a lesson, in the order written,
/// whatever `z` says. Until that file exists, or when it cannot be parsed,
/// `context.md` is the lesson source. This must not fail a lifecycle command.
fn module_lesson_lines(root: &Path, module: &str) -> Option<(String, Vec<String>)> {
    let layers = module_layers_path(root, module);
    if root.join(&layers).is_file()
        && let Ok(text) = crate::util::read_project_string(root, &root.join(&layers), crate::util::MAX_SPEC_FILE_BYTES)
        && let Ok(document) = threemd::parse(&text)
    {
        let mut lines = Vec::new();
        for plane in document.planes.into_iter().skip(1) {
            lines.extend(context_substantive_lines(module, &plane.body));
        }
        return Some((layers, lines));
    }
    let relative = module_context_path(root, module);
    let text = crate::util::read_project_string(root, &root.join(&relative), crate::util::MAX_SPEC_FILE_BYTES).ok()?;
    Some((relative, context_substantive_lines(module, &text)))
}

/// The file a module's lessons are folded into.
fn lesson_file_for_module(root: &Path, module: &str) -> String {
    let layers = module_layers_path(root, module);
    if root.join(&layers).is_file() {
        layers
    } else {
        module_context_path(root, module)
    }
}

/// How much of a lesson or principles file the open-change briefing quotes.
///
/// A wall of text at creation time gets scrolled past. Twenty lines, or 1,200 characters,
/// whichever comes first, is enough to see the lesson. The path names the rest.
const BRIEFING_MAX_LINES: usize = 20;
const BRIEFING_MAX_CHARS: usize = 1_200;

/// One module context that already holds substantive lessons.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct LessonBriefing {
    pub path: String,
    pub lines: usize,
    pub excerpt: String,
    pub truncated: bool,
}

/// The project's principles file, when `.specsync/sdd.json` names one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct PrinciplesBriefing {
    pub path: String,
    pub excerpt: String,
    pub truncated: bool,
    pub missing: bool,
}

/// Lessons and principles computed when a change is opened. Not stored on the record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct OpenChangeBriefing {
    pub lessons: Vec<LessonBriefing>,
    pub principles: Option<PrinciplesBriefing>,
}

/// What a change should be shown before anyone writes more of it.
///
/// An unreadable context or principles file is omitted or marked missing. This never fails
/// the caller: it is an authoring affordance, same as [`accumulated_lessons`].
pub(crate) fn open_change_briefing(root: &Path, record: &ChangeRecord) -> OpenChangeBriefing {
    let mut lessons = Vec::new();
    for module in &record.affected_specs {
        let Some((relative, substantive)) = module_lesson_lines(root, module) else {
            continue;
        };
        if substantive.is_empty() {
            continue;
        }
        let (excerpt, truncated) = bounded_excerpt(&substantive);
        lessons.push(LessonBriefing {
            path: relative,
            lines: substantive.len(),
            excerpt,
            truncated,
        });
    }
    let principles = load_policy(root)
        .and_then(|policy| policy.principles_file)
        .map(|path| match read_principles(root, &path) {
            Some(text) => {
                let lines = principles_excerpt_lines(&text);
                let (excerpt, truncated) = bounded_excerpt(&lines);
                PrinciplesBriefing {
                    path,
                    excerpt,
                    truncated,
                    missing: false,
                }
            }
            None => PrinciplesBriefing {
                path,
                excerpt: String::new(),
                truncated: false,
                missing: true,
            },
        });
    OpenChangeBriefing {
        lessons,
        principles,
    }
}

fn context_substantive_lines(module: &str, text: &str) -> Vec<String> {
    let scaffold = crate::generator::generated_context_scaffold(module);
    let scaffold_lines: std::collections::HashSet<&str> = scaffold.lines().map(str::trim).collect();
    let text = strip_html_comments(text);
    strip_frontmatter(&text)
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty()
                || line.starts_with("<!--")
                || line.starts_with('#')
                || scaffold_lines.contains(line)
            {
                None
            } else {
                Some(line.to_string())
            }
        })
        .collect()
}

fn principles_excerpt_lines(text: &str) -> Vec<String> {
    let text = strip_html_comments(text);
    strip_frontmatter(&text)
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with("<!--") {
                None
            } else {
                Some(line.to_string())
            }
        })
        .collect()
}

fn read_principles(root: &Path, path: &str) -> Option<String> {
    let absolute = safe_project_path(root, path).ok()?;
    crate::util::read_project_string(root, &absolute, crate::util::MAX_SPEC_FILE_BYTES).ok()
}

fn bounded_excerpt(lines: &[String]) -> (String, bool) {
    let mut kept = Vec::new();
    let mut chars = 0usize;
    for line in lines {
        if kept.len() >= BRIEFING_MAX_LINES {
            return (kept.join("\n"), true);
        }
        let extra = if kept.is_empty() { 0 } else { 1 };
        if chars + extra + line.chars().count() > BRIEFING_MAX_CHARS {
            if kept.is_empty() {
                let excerpt = line.chars().take(BRIEFING_MAX_CHARS).collect::<String>();
                return (excerpt, true);
            }
            return (kept.join("\n"), true);
        }
        chars += extra + line.chars().count();
        kept.push(line.clone());
    }
    (kept.join("\n"), false)
}

/// The context files this change's lessons should be folded into at archival.
///
/// Returns empty when the change cannot be loaded or owns no specs, which the caller renders as
/// the plain merge instruction. Same reason as above: never fail a completed finalize over an
/// authoring affordance.
pub(crate) fn lesson_fold_targets(root: &Path, id: &str) -> Vec<String> {
    load_change(root, id)
        .map(|record| {
            record
                .affected_specs
                .iter()
                .map(|module| lesson_file_for_module(root, module))
                .collect()
        })
        .unwrap_or_default()
}

/// The hash cache `specsync check` rewrites beside the lifecycle ledgers. `init` ignores it; it
/// is named as lifecycle-owned so a project that does not ignore it still commits its own cache.
const HASH_CACHE_PATH: &str = ".specsync/hashes.json";

/// What a lifecycle commit for one change may stage, and what it must neither stage nor report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LifecycleCommitScope {
    /// Untracked paths the lifecycle wrote or the change owns. A lifecycle commit stages these.
    pub(crate) owned: Vec<String>,
    /// Lifecycle runtime files: the project lock and an in-flight transaction journal. They are
    /// never committed, and never reported as left out either, because they are nobody's delivery
    /// and the project-input digest already excludes them.
    pub(crate) runtime: Vec<String>,
}

/// Which untracked paths a lifecycle commit for this change may stage, and which runtime files it
/// must leave alone.
///
/// `change check --commit` and `change ship --push` staged with `git add -A`, which swept every
/// untracked, non-ignored file in the project into a pushed commit: a private debug archive, an
/// agent's scratch directory, an experiment script. Tracked edits are the delivery, and the
/// command layer stages all of them. An untracked file is the lifecycle's to commit only when the
/// lifecycle wrote it or the change owns it, and this is the one answer to which files those are:
///
/// - the active workspace. `finalize` empties it by moving it, so staging the removal of its
///   tracked files needs this path as well;
/// - the archive package, once `finalize` has moved the workspace there;
/// - each affected spec's canonical spec file, its companions and this change's history
///   fragment (REQ-change-159), resolved through the same registry-aware resolver materialization
///   writes through, so the two cannot name different files. Only those files, never the whole
///   directory: a stray file there is not a spec;
/// - the lifecycle ledgers: the sequence ledger the staging path floors, the workflow-v2 and
///   legacy-archive baselines, the bootstrap record, and the hash cache. `change new` writes the
///   workflow-v2 baseline in a freshly adopted project, and it has to reach history with the first
///   change or every later reader of that change fails its origin check.
///
/// The paths are project-relative with forward slashes, sorted and deduplicated. The change's
/// `affected_paths` are deliberately absent. They are prefixes as broad as `src/` or `.`, and
/// owning every untracked file under them is the sweep this exists to stop. A new source file
/// joins the delivery when its author stages it.
pub(crate) fn lifecycle_commit_scope(
    root: &Path,
    id: &str,
) -> Result<LifecycleCommitScope, String> {
    let record = load_change(root, id)?;
    let mut owned = BTreeSet::new();
    owned.insert(portable_project_path(root, &change_dir(root, &record.id)));
    owned.insert(portable_project_path(
        root,
        &find_change_dir(root, &record.id)?,
    ));
    let specs_dir = crate::config::load_config(root).specs_dir;
    for module in &record.affected_specs {
        let (spec, _) = canonical_module_paths(root, &specs_dir, module)?;
        owned.insert(portable_project_path(root, &spec));
        owned.insert(portable_project_path(
            root,
            &history_fragment_path(&spec, &record.id),
        ));
        if let Some(directory) = spec.parent() {
            for companion in canonical_companion_names(module) {
                owned.insert(portable_project_path(root, &directory.join(companion)));
            }
        }
    }
    for ledger in [
        SEQUENCE_PATH,
        WORKFLOW_V2_BASELINE_PATH,
        LEGACY_BASELINE_PATH,
        BOOTSTRAP_RECORD_PATH,
        HASH_CACHE_PATH,
    ] {
        owned.insert(ledger.to_string());
    }
    Ok(LifecycleCommitScope {
        owned: owned.into_iter().collect(),
        runtime: vec![LOCK_PATH.to_string(), TRANSACTION_PATH.to_string()],
    })
}

/// Assemble the material an agent needs to fold this change's lessons into the SPEC's context.
///
/// Lessons belong in `specs/<module>/context.md`, not in the change — a per-change lessons file
/// dies with the change, and the point is that a module accumulates what was learned about it
/// across every change that touched it (docs/6-0-findings.md, finding 10).
///
/// This does not write the lessons. SpecSync must not shell out to a particular agent, and it
/// does not need to: the agent driving the lifecycle just ran `finalize`. So `finalize` assembles
/// the bundle and `next_action` names the step. Neither blocking nor nagging.
///
/// Everything here is read from disk. No network, so `finalize` keeps working offline and in CI.
fn write_lesson_bundle(root: &Path, record: &ChangeRecord, archive: &Path) -> Result<(), String> {
    let mut out = String::new();
    out.push_str(&format!("# Lesson bundle: {}\n\n", record.id));
    out.push_str(
        "Material for folding this change's lessons into each affected module's lesson file.\n\
         Synthesise from what actually happened below; do not restate the change description.\n\n",
    );

    out.push_str("## What this change was\n\n");
    out.push_str(&format!("- **Title**: {}\n", record.title));
    out.push_str(&format!("- **Kind**: {:?}\n", record.kind));
    if !record.affected_specs.is_empty() {
        out.push_str(&format!(
            "- **Specs**: {}\n",
            record.affected_specs.join(", ")
        ));
    }
    if !record.affected_paths.is_empty() {
        out.push_str(&format!(
            "- **Paths**: {}\n",
            record.affected_paths.join(", ")
        ));
    }
    for criterion in &record.acceptance_criteria {
        out.push_str(&format!("- **Acceptance**: {criterion}\n"));
    }
    out.push('\n');

    if let Ok(verification) = load_verification(root, record) {
        out.push_str("## Evidence\n\n");
        if let Some(commit) = &verification.commit {
            out.push_str(&format!("- Verification commit: `{commit}`\n"));
        }
        if let Some(base) = &record.base_commit {
            out.push_str(&format!("- Base commit: `{base}`\n"));
        }
        let commands: Vec<&str> = verification
            .commands
            .iter()
            .map(|command| command.command.as_str())
            .collect();
        if !commands.is_empty() {
            out.push_str(&format!("- Verified by: `{}`\n", commands.join("`, `")));
        }
        out.push('\n');
    }

    // The change's own working record is the richest source and is exactly what would otherwise
    // be lost: it is archived with the change and read by nobody afterwards.
    for artifact in ["context", "design", "testing"] {
        let path = archive.join(format!("{artifact}.md"));
        let Ok(text) = crate::util::read_project_string(root, &path, crate::util::MAX_SPEC_FILE_BYTES) else {
            continue;
        };
        let body = strip_frontmatter(&text).trim().to_string();
        if body.is_empty() {
            continue;
        }
        out.push_str(&format!("## From the change's {artifact}.md\n\n"));
        out.push_str(&body);
        out.push_str("\n\n");
    }

    out.push_str("## Where these lessons go\n\n");
    if record.affected_specs.is_empty() {
        out.push_str(
            "This change declared no affected specs, so there is no module context to fold into.\n",
        );
    } else {
        for module in &record.affected_specs {
            out.push_str(&format!("- `{}`\n", lesson_file_for_module(root, module)));
        }
    }

    // Durable like every other artifact this lifecycle writes: a crash mid-write would leave a
    // TRUNCATED bundle, and truncated lessons read exactly like lessons nobody wrote — the same
    // failure this whole change exists to prevent.
    atomic_write_durable(root, &archive.join(LESSON_BUNDLE_FILE), out.as_bytes())
        .map_err(|error| format!("failed to write lesson bundle: {error}"))
}

fn archive_change_with_options(
    root: &Path,
    id: &str,
    force_finalize_failure: bool,
    allow_delivery_diff: bool,
) -> Result<PathBuf, String> {
    let _lock = acquire_project_lock(root)?;
    list_changes_checked(root)?;
    let located = find_change_dir(root, id)?;
    let record = load_change(root, id)?;
    require_state(&record, &[ChangeState::Accepted], "archive the change")?;
    // A missing approvals ledger is named before any read of it can fail with a bare error.
    if change_dir(root, &record.id).is_dir()
        && !change_dir(root, &record.id).join("approvals.json").exists()
    {
        approvals_ledger_held_by_history(root, &record)?;
    }
    validate_acceptance_owner_correction_records(&record)?;
    let source = change_dir(root, &record.id);
    let archive_root = root.join(ARCHIVE_PATH);
    let moved_destination =
        (!source.exists() && located.parent() == Some(archive_root.as_path()) && located.is_dir())
            .then_some(located);
    let resume_post_move = moved_destination.is_some();
    let destination = moved_destination
        .unwrap_or_else(|| archive_root.join(format!("{}-{}", today(), record.id)));
    if destination.exists() && !resume_post_move {
        return Err(format!(
            "archive destination already exists: {}",
            destination.display()
        ));
    }
    // Which in-flight changes cover this change's changed inputs for now; its archive records
    // them (#657).
    let provisional_coverage = ensure_archiving_closing_approval_valid(root, &record)?;
    if !allow_delivery_diff
        && let Some(policy) = load_policy_checked(root)?
        && policy.enabled
        && policy.require_change_for_meaningful_files
    {
        let delivery_diff = uncovered_meaningful_paths(root, &policy, &[])?;
        if delivery_diff
            .iter()
            .any(|path| record_covers_project_path(root, &record, path))
        {
            return Err(
                "cannot archive while this delivery diff still depends on the change for path coverage; archive after merge"
                    .into(),
            );
        }
    }
    // REQ-change-166 (#428): archive only approvals that Git history holds, before anything is
    // written. A post-move resume has no active workspace left, so the moved package's ledger is
    // held to the history of the path it was committed at (Codex on #1120).
    if resume_post_move {
        approvals_ledger_held_by_history_at(root, &record, &destination.join("approvals.json"))?;
    } else {
        approvals_ledger_held_by_history(root, &record)?;
    }
    let current_location = if resume_post_move {
        destination.as_path()
    } else {
        source.as_path()
    };
    let computed_coverage = if provisional_coverage.is_empty() {
        None
    } else {
        Some(json_content(&serde_json::json!({
            "schema_version": 1,
            "change_id": record.id,
            "covered_by": provisional_coverage
                .iter()
                .map(|(path, change)| serde_json::json!({ "path": path, "change": change }))
                .collect::<Vec<_>>(),
        }))?)
    };
    let read_coverage = |directory: &Path| -> Result<Option<Vec<u8>>, String> {
        let path = directory.join(PROVISIONAL_COVERAGE_FILE);
        validate_prepared_transaction_target(root, &path)?;
        match crate::util::read_project_bytes(root, &path, crate::util::MAX_STATE_FILE_BYTES) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    };
    let coverage_conflict = |directory: &Path| {
        format!(
            "unexpected archive coverage at {}; move it aside and retry archival",
            directory.join(PROVISIONAL_COVERAGE_FILE).display()
        )
    };
    let original_coverage = read_coverage(current_location)
        .map_err(|error| format!("{}: {error}", coverage_conflict(current_location)))?;
    // A moved package may carry coverage generated by an earlier attempt. Recompute it
    // here and retain it only when its bytes agree with the current closing validation.
    if original_coverage.is_some()
        && (!resume_post_move
            || original_coverage.as_deref() != computed_coverage.as_deref().map(str::as_bytes))
    {
        return Err(coverage_conflict(current_location));
    }
    let coverage_to_publish = computed_coverage.filter(|_| original_coverage.is_none());
    let original_state_bytes = crate::util::read_project_bytes(root, &current_location.join("state.json"), crate::util::MAX_STATE_FILE_BYTES)
        .map_err(|error| format!("failed to preserve accepted state before archive: {error}"))?;
    let original_markdown_bytes = crate::util::read_project_bytes(root, &current_location.join("change.md"), crate::util::MAX_STATE_FILE_BYTES)
        .map_err(|error| format!("failed to preserve accepted change before archive: {error}"))?;
    if let Some(parent) = destination.parent() {
        crate::util::create_project_dir(root, parent).map_err(|error| error.to_string())?;
    }
    // The package is being closed out of the change's own active workspace by this process, so
    // the closing evidence under `current_location` may speak for a generation history has not
    // seen yet -- but only here, and only under `closing_ledger_extends_all_introductions`. A
    // post-move resume found its package already in the archive and gets no such token, because
    // that shape is what an attacker reanimating a committed package presents.
    let pending_close = (!resume_post_move).then_some(PendingArchiveClose {
        package: current_location,
    });
    let accepted_snapshot = current_location.join("accepted-state.json");
    let accepted_state_bytes =
        authenticated_accepted_transition_for(root, &record, pending_close.as_ref())
            .map(|(_, bytes, _)| bytes)
            .unwrap_or_else(|_| original_state_bytes.clone());
    atomic_write_durable(root, &accepted_snapshot, &accepted_state_bytes)
        .map_err(|error| format!("failed to stage authenticated accepted state: {error}"))?;
    // Structural roster (REQ-change-124). The change being archived had its own history checked
    // by `load_change` and is validated in full below; other archives are read from their own
    // bytes, and an archive the graph pass relies on proves its own history inside
    // `AcceptedInputValidationMemo::authenticate`.
    let mut simulated = list_all_changes_structural(root)?;
    let mut archived_projection = record.clone();
    archived_projection.state = ChangeState::Archived;
    if let Err(error) = match pending_close.as_ref() {
        Some(pending) => validate_archived_integrity_closing(root, &archived_projection, pending),
        None => validate_archived_integrity(root, &archived_projection),
    } {
        let _ = remove_file_durable(root, &accepted_snapshot);
        return Err(format!(
            "archive target historical-integrity preflight failed: {error}"
        ));
    }
    simulated.insert(record.id.clone(), archived_projection);
    // The projection is also the one successor that can cover a change this package supersedes,
    // and the token is what lets it speak for itself here: without it the walk judged the package
    // by a history whose closing commit has not been made, refused it silently, and reported the
    // superseded change as uncovered during the very finalize that was covering it.
    // One read-only graph pass, discarded before the archive move. No memo crosses a write.
    let mut visiting = BTreeSet::new();
    let mut memo = AcceptedInputValidationMemo::default();
    for candidate in simulated
        .values()
        .filter(|candidate| candidate.state == ChangeState::Accepted)
    {
        if let Err(error) = validate_accepted_inputs_recursive(
            root,
            candidate,
            &simulated,
            &mut visiting,
            &mut memo,
            pending_close.as_ref(),
        ) {
            drop(memo);
            let _ = remove_file_durable(root, &accepted_snapshot);
            // REQ-change-168: the stale change cannot be archived either, so the two wait on
            // each other until it is reopened or a covering change is accepted.
            return Err(format!(
                "archive post-move preflight would invalidate `{}`: {error}. `{}` cannot be archived either until it is reopened or a covering change is accepted, so the two wait on each other",
                candidate.id, candidate.id
            ));
        }
    }
    drop(memo);
    if !resume_post_move && let Err(error) = rename_durable(root, &source, &destination) {
        let _ = remove_file_durable(root, &accepted_snapshot);
        return Err(format!(
            "failed to archive {} to {}: {error}",
            source.display(),
            destination.display()
        ));
    }
    let mut archived = record.clone();
    archived.state = ChangeState::Archived;
    archived.updated_at = now();
    let mut coverage_write_attempted = false;
    let finalize = if force_finalize_failure {
        Err("forced post-move archive finalization failure".to_string())
    } else {
        (|| {
            if read_coverage(&destination)
                .map_err(|error| format!("{}: {error}", coverage_conflict(&destination)))?
                != original_coverage
            {
                return Err(coverage_conflict(&destination));
            }
            // The package has moved, so the archived state rewrites the state.json it carried.
            let state = json_content_keeping_unknown_members(
                root,
                &destination.join("state.json"),
                relay_gated_record(root, &destination, &archived).as_ref(),
            )?;
            let mut prepared = vec![
                (destination.join("state.json"), state),
                (
                    destination.join("change.md"),
                    change_markdown_content(&archived),
                ),
            ];
            if let Some(content) = &coverage_to_publish {
                prepared.push((destination.join(PROVISIONAL_COVERAGE_FILE), content.clone()));
                coverage_write_attempted = true;
            }
            write_prepared_files(root, &prepared)
        })()
    };
    let restore_package_files = || {
        atomic_write_durable(root, &destination.join("state.json"), &original_state_bytes)?;
        atomic_write_durable(
            root,
            &destination.join("change.md"),
            &original_markdown_bytes,
        )?;
        // Historical validation runs after the publication journal has been cleared.
        if let Some(expected) = coverage_to_publish.as_deref().filter(|_| coverage_write_attempted)
            && let Some(bytes) = read_coverage(&destination)?
        {
            if bytes != expected.as_bytes() {
                return Err(coverage_conflict(&destination));
            }
            remove_file_durable(root, &destination.join(PROVISIONAL_COVERAGE_FILE))?;
        }
        Ok(())
    };
    if let Err(error) = finalize {
        if resume_post_move {
            let restore = restore_package_files();
            return match restore {
                Ok(()) => Err(format!(
                    "failed to finalize archive; post-move destination remains retryable: {error}"
                )),
                Err(restore_error) => Err(format!(
                    "failed to finalize archive ({error}) and restore retryable destination ({restore_error})"
                )),
            };
        }
        let restore = restore_package_files()
            .and_then(|()| remove_file_durable(root, &destination.join("accepted-state.json")))
            .and_then(|()| rename_durable(root, &destination, &source));
        return match restore {
            Ok(()) => Err(format!(
                "failed to finalize archive; source restored: {error}"
            )),
            Err(restore_error) => Err(format!(
                "failed to finalize archive ({error}) and restore source ({restore_error})"
            )),
        };
    }
    let moved_close = (!resume_post_move).then_some(PendingArchiveClose {
        package: &destination,
    });
    if let Err(error) = match moved_close.as_ref() {
        Some(pending) => validate_archived_integrity_closing(root, &archived, pending),
        None => validate_archived_integrity(root, &archived),
    } {
        if resume_post_move {
            let restore = restore_package_files();
            return match restore {
                Ok(()) => Err(format!(
                    "archived evidence failed validation; post-move destination remains retryable: {error}"
                )),
                Err(restore_error) => Err(format!(
                    "archived evidence failed validation ({error}) and restore retryable destination ({restore_error})"
                )),
            };
        }
        let restore = restore_package_files()
            .and_then(|()| remove_file_durable(root, &destination.join("accepted-state.json")))
            .and_then(|()| rename_durable(root, &destination, &source));
        return match restore {
            Ok(()) => Err(format!(
                "archived evidence failed post-move validation; source restored: {error}"
            )),
            Err(restore_error) => Err(format!(
                "archived evidence failed validation ({error}) and restore ({restore_error})"
            )),
        };
    }
    // Git cannot represent an empty directory, so one committed into an archive
    // package survives a checkout of any commit that predates the package while
    // every tracked sibling disappears. What is left is a husk: a dated
    // directory with no `state.json`, invisible to `git status`. Prune after
    // validation so the rollback paths above still restore an intact source.
    prune_empty_package_directories(&destination);
    Ok(destination)
}

/// Removes directories that hold no regular file at any depth, deepest first.
///
/// An archived package is immutable history; a directory that git could not
/// commit carries no information and is exactly what a later checkout strands.
/// Best effort by design — failing to remove an empty directory must not undo
/// an archive that already validated.
fn prune_empty_package_directories(package: &Path) {
    let mut directories = Vec::new();
    collect_package_directories(package, &mut directories);
    // Deepest first, so a parent emptied by its children is removed in the same pass.
    directories.sort_by_key(|path| std::cmp::Reverse(path.components().count()));
    for directory in directories {
        // checked project write: removes empty directories inside the package just moved by a rename whose paths were refused as links; rmdir never follows a link
        let _ = fs::remove_dir(&directory);
    }
}

fn collect_package_directories(directory: &Path, found: &mut Vec<PathBuf>) {
    // not a project file read: lists the archived package SpecSync just moved, entering only real folders (file_type never follows a link)
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            collect_package_directories(&path, found);
            found.push(path);
        }
    }
}

pub fn summarize_change(root: &Path, record: &ChangeRecord) -> ChangeSummary {
    summarize_change_with_strict(root, record, false)
}

pub fn summarize_change_with_strict(
    root: &Path,
    record: &ChangeRecord,
    explicit_strict: bool,
) -> ChangeSummary {
    let effective = effective_change_definition(root, record).ok();
    summarize_change_with_effective(root, record, explicit_strict, effective.as_ref())
}

/// Never `Safe`: review and finalize refuse a change the remote default already archived, so a
/// fresh session must first rebase off the stale copy (REQ-change-129).
fn upstream_archive_handoff(id: &str, upstream: &UpstreamArchive) -> HandoffSummary {
    HandoffSummary {
        readiness: HandoffReadiness::NotYet,
        reason: match upstream {
            UpstreamArchive::Archived { .. } => {
                "this change is already archived on the remote default, so review and finalize refuse it here"
            }
            UpstreamArchive::CannotTell { .. } => {
                "the remote default's archive cannot be read, so review and finalize cannot tell whether this change is already archived there and refuse it here"
            }
        }
        .into(),
        resume: format!("specsync change status {id}"),
        before_clearing: vec![upstream_archive_message(id, upstream)],
    }
}

/// Never `Safe`: an invalid or overlapping `verification_ignored_paths` entry refuses this
/// change's check, review and finalize, so a lifecycle verdict would name a step that cannot run.
/// Ranks after a sequence freeze and before the upstream archive, as `next_action` does (#937).
fn verification_ignored_handoff(id: &str) -> HandoffSummary {
    HandoffSummary {
        readiness: HandoffReadiness::NotYet,
        reason: "the `verification_ignored_paths` policy refuses this change's check, review and finalize, so a fresh session would resume at a step that cannot run".into(),
        resume: format!("specsync change status {id}"),
        before_clearing: vec![
            "fix the `verification_ignored_paths` entry in `.specsync/sdd.json` named under Next".into(),
        ],
    }
}

/// The handoff verdict for one change, from the same signals `summarize_change` reads — but
/// gathered only as far as the state needs. An archived record reads the same terminal-evidence
/// verdict `ChangeSummary` carries: an archive that fails its integrity check is not safe to
/// leave, and assuming it was let the text line call `safe` what JSON reported as
/// `corrupt-history` (#880). Inside a read scope that verdict is memoized, so the `Next:` and
/// `Handoff:` lines of one text result share one walk.
pub fn handoff_summary(root: &Path, record: &ChangeRecord) -> HandoffSummary {
    let sequence_frozen = sequence_ledger_freeze_next_action(root).is_some();
    let mut signals = HandoffSignals {
        state: record.state,
        workflow_version: record.workflow_version,
        sequence_frozen,
        open_questions: false,
        artifacts_complete: true,
        approval_valid: true,
        correction_valid: true,
        scoped_edits_uncommitted: None,
        verification_current: true,
        scoped_review_current: true,
        terminal_evidence_stale: false,
        corrupt_archive: None,
    };
    if sequence_frozen {
        return classify_handoff(&record.id, &signals);
    }
    if record.state != ChangeState::Archived
        && ensure_change_clear_of_verification_ignored(root, record).is_err()
    {
        return verification_ignored_handoff(&record.id);
    }
    if let Some(upstream) = upstream_archive_of(root, record) {
        return upstream_archive_handoff(&record.id, &upstream);
    }
    match record.state {
        ChangeState::Retired => {
            return HandoffSummary { readiness: HandoffReadiness::Conditional,
                reason: retirement_next_action(root, record),
                resume: format!("specsync change status {}", record.id), before_clearing: Vec::new() };
        }
        ChangeState::Archived => {
            signals.corrupt_archive =
                corrupt_archive_signal(root, record, Some(&terminal_evidence_summary(root, record)));
        }
        ChangeState::Draft => {
            signals.open_questions = !next_questions_for(root, record).is_empty();
            signals.artifacts_complete =
                signals.open_questions || validate_artifacts(root, record).is_ok();
        }
        ChangeState::Approved | ChangeState::Implementing | ChangeState::Verifying => {
            signals.approval_valid = approval_currency(root, record).current;
            if signals.approval_valid {
                signals.scoped_edits_uncommitted = scoped_edits_uncommitted(root, record);
            }
            if record.state == ChangeState::Verifying
                && signals.approval_valid
                && signals.scoped_edits_uncommitted != Some(true)
            {
                signals.verification_current = load_verification(root, record)
                    .is_ok_and(|verification| verification_is_current(root, record, &verification));
                signals.scoped_review_current = signals.verification_current
                    && load_scoped_review(root, record)
                        .is_ok_and(|review| scoped_review_is_current(root, record, &review));
            }
        }
        ChangeState::Accepted => {
            signals.correction_valid = effective_change_definition(root, record).is_ok();
            if signals.correction_valid && record.workflow_version < 2 {
                signals.terminal_evidence_stale = ensure_closing_approval_valid(root, record)
                    .is_err()
                    || terminal_evidence_summary(root, record).validity
                        == TerminalEvidenceValidity::Stale;
            }
        }
    }
    classify_handoff(&record.id, &signals)
}

/// Decides handoff readiness from gathered lifecycle signals. Pure: the strings are built from
/// literals and `id` only, so nothing digest-bearing can reach a text line through it.
///
/// The order is the order a fresh session would trip over things. A project-wide freeze comes
/// first because it blocks every verb. A Draft is never `Safe` — approval is the first boundary
/// `change status` can resume from, so until then the intent lives in this session. Once
/// approved, a stale definition digest means the definition was edited after approval and only
/// this session knows whether that was meant. Then uncommitted edits under the change's paths:
/// the work is on disk, but nothing records why it was made. Then evidence currency: a stale
/// check is redone, not lost, so that is `Conditional`. Evidence under `.specsync/` is never a
/// signal — `review` then `finalize` runs with it uncommitted by design.
pub fn classify_handoff(id: &str, signals: &HandoffSignals) -> HandoffSummary {
    let resume = format!("specsync change status {id}");
    let approve = format!("run `specsync change approve {id} --actor <name>`");
    let change_md = format!("`.specsync/changes/{id}/change.md`");
    let (readiness, reason, before_clearing): (HandoffReadiness, &str, Vec<String>) = if signals
        .sequence_frozen
    {
        (
            HandoffReadiness::NotYet,
            "the change-sequence ledger is frozen project-wide, and a fresh session inherits the block without knowing what caused it",
            vec!["clear the freeze named under Next".into()],
        )
    } else {
        match signals.state {
            ChangeState::Retired => (HandoffReadiness::Conditional,
                "retired without implementation acceptance; validate retained custody before relying on this disposition", Vec::new()),
            ChangeState::Archived => match &signals.corrupt_archive {
                Some(corrupt) => (
                    HandoffReadiness::NotYet,
                    "the archive fails its integrity check, so a fresh session cannot trust it, and only this session may know what changed it",
                    vec![corrupt_archive_recovery(id, corrupt)],
                ),
                None => (
                    HandoffReadiness::Safe,
                    "the change is archived; nothing this session knows is still needed",
                    Vec::new(),
                ),
            },
            ChangeState::Draft if signals.open_questions => (
                HandoffReadiness::Conditional,
                "the interview is unfinished, so what this session has decided is not recorded yet",
                vec![
                    format!(
                        "run `specsync change answer {id} <question> <answer>` for each remaining question"
                    ),
                    format!("or write the undecided points into {change_md}"),
                ],
            ),
            ChangeState::Draft if !signals.artifacts_complete => (
                HandoffReadiness::Conditional,
                "selected artifacts still carry stubs and the definition is unapproved, so the intent behind them lives only here",
                vec![
                    format!(
                        "finish the selected artifacts, then {approve} — approval is the first boundary a fresh session resumes from"
                    ),
                    format!("or write the open decisions into {change_md}"),
                ],
            ),
            ChangeState::Draft => (
                HandoffReadiness::Conditional,
                "the definition is complete but unapproved; approval pins what this session decided",
                vec![approve.clone()],
            ),
            ChangeState::Approved | ChangeState::Implementing | ChangeState::Verifying
                if !signals.approval_valid =>
            {
                (
                    HandoffReadiness::NotYet,
                    "the definition changed after it was approved, and only this session knows whether that edit was intended",
                    vec![format!(
                        "review the definition, then {approve} to re-pin it — or revert the edit"
                    )],
                )
            }
            ChangeState::Approved | ChangeState::Implementing | ChangeState::Verifying
                if signals.scoped_edits_uncommitted == Some(true) =>
            {
                (
                    HandoffReadiness::Conditional,
                    "uncommitted edits sit under this change's paths, and nothing on disk records why they were made",
                    vec![
                        "commit the work in progress".into(),
                        format!("or write its intent and open ends into {change_md}"),
                    ],
                )
            }
            ChangeState::Verifying if signals.workflow_version < 2 => (
                HandoffReadiness::Conditional,
                "a workflow-v1 change still closes through verify then accept then archive",
                vec![format!(
                    "run `specsync change verify {id}`, then `specsync change accept {id}`, then `specsync change archive {id}`"
                )],
            ),
            ChangeState::Verifying if !signals.verification_current => (
                HandoffReadiness::Conditional,
                "the tree moved after the last check, so a fresh session would resume from evidence that no longer matches",
                vec![format!("run `specsync change check {id} --commit`")],
            ),
            ChangeState::Verifying if !signals.scoped_review_current => (
                HandoffReadiness::Safe,
                // Currency is this working tree. `change check` without `--commit`
                // leaves the change directory untracked, and an empty path list
                // counts as clean, so this branch has not seen a commit.
                "verification is current for this working tree; a fresh session here resumes at the independent review",
                Vec::new(),
            ),
            ChangeState::Verifying => (
                HandoffReadiness::Safe,
                "verification and review are current; a fresh session resumes at finalize — do not commit before it runs",
                Vec::new(),
            ),
            ChangeState::Approved | ChangeState::Implementing => (
                HandoffReadiness::Safe,
                "the approval pins the definition; a fresh session in this tree resumes at `change check`",
                Vec::new(),
            ),
            ChangeState::Accepted if !signals.correction_valid => (
                HandoffReadiness::NotYet,
                "the correction ledger is invalid, so a fresh session cannot trust the accepted definition",
                vec![format!(
                    "restore `.specsync/changes/{id}/corrections.json` from trusted history"
                )],
            ),
            ChangeState::Accepted if signals.workflow_version >= 2 => (
                HandoffReadiness::Safe,
                "acceptance is recorded and finalize needs nothing from this session — do not commit before it runs",
                Vec::new(),
            ),
            ChangeState::Accepted if signals.terminal_evidence_stale => (
                HandoffReadiness::NotYet,
                "the accepted evidence went stale, and the reason is known only here",
                vec![format!(
                    "run `specsync change reopen {id} --actor <name> --reason <reason>` while the reason is still known"
                )],
            ),
            ChangeState::Accepted => (
                HandoffReadiness::Safe,
                "the accepted evidence is current; a fresh session archives from the record on disk",
                Vec::new(),
            ),
        }
    };
    HandoffSummary {
        readiness,
        reason: reason.into(),
        resume,
        before_clearing,
    }
}

/// The step that restores an archive failing its integrity check, ending with the status read
/// that confirms it. When the package differs from `HEAD` the committed bytes are one command
/// away; when the damage is committed, the commit that archived the package holds them; when the
/// package is intact, the failing evidence is elsewhere and the status JSON names it. Built from
/// literals, the change ID and the package path only — never a digest — and every interpolated
/// word is quoted as one shell word, because a change ID or archive directory may carry `;`, `$`
/// or spaces and the step is meant to be copied into a shell (#901 review). Each package path is a
/// literal Git pathspec (#929), each status command puts `--` before the ID so an ID that begins
/// with `-` is not read as a flag (#930), and a control byte in a directory name is printed as an
/// escape that bash still reads as that byte (#931, CHANGE-7.b).
fn corrupt_archive_recovery(id: &str, corrupt: &CorruptArchive) -> String {
    let id = printable_shell_word(id);
    let status = format!("specsync change status -- {id}");
    let literal = |path: &str| printable_shell_word(&literal_pathspec(path));
    match corrupt {
        CorruptArchive::DiffersFromHead { package } => format!(
            "run `git restore --source=HEAD --staged --worktree -- {}` to put back the committed archive, then `{status}`",
            literal(package)
        ),
        CorruptArchive::DamageCommitted { package } => format!(
            "run `git restore --source=<commit> --staged --worktree -- {}` with the commit that archived it (`git log -1 --diff-filter=A --format=%H -- {}`), commit the restore, then run `{status}`",
            literal(package),
            literal(&format!("{package}/state.json"))
        ),
        CorruptArchive::OutsidePackage => format!(
            "run `specsync change status --json -- {id}`, restore what its `summary.terminal_evidence.reason` names from trusted Git history, then run `{status}`"
        ),
    }
}

/// `text` as one shell word for a printed step: what `shell_quote` gives when it holds no control
/// character. Otherwise it is written in `$'...'` quoting, with `\\`, `\'` and a `\xHH` escape for
/// each byte of each control character, so the printed step holds no control byte and cannot add
/// lines or terminal commands to the output, while bash still reads the exact name (#931,
/// CHANGE-7.b).
fn printable_shell_word(text: &str) -> String {
    if !text.chars().any(char::is_control) {
        return shell_quote(text);
    }
    let mut word = String::from("$'");
    for character in text.chars() {
        match character {
            '\\' => word.push_str("\\\\"),
            '\'' => word.push_str("\\'"),
            control if control.is_control() => {
                let mut bytes = [0_u8; 4];
                for byte in control.encode_utf8(&mut bytes).as_bytes() {
                    word.push_str(&format!("\\x{byte:02x}"));
                }
            }
            other => word.push(other),
        }
    }
    word.push('\'');
    word
}

/// Single-quotes `text` as one POSIX shell word: nothing inside single quotes is expanded, and an
/// embedded `'` closes, escapes and reopens. The same quoting `commands::merge` uses for the
/// merge-driver command line.
fn shell_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

/// The restore step for an archived record whose terminal evidence is `corrupt-history`, for the
/// text adapters' `Next:` line; `None` for any other state or an archive that authenticates.
/// The same string `ChangeSummary.next_action` and the handoff's first step carry.
pub fn corrupt_archive_recovery_for_guidance(root: &Path, record: &ChangeRecord) -> Option<String> {
    if record.state != ChangeState::Archived {
        return None;
    }
    corrupt_archive_signal(root, record, Some(&terminal_evidence_summary(root, record)))
        .map(|corrupt| corrupt_archive_recovery(&record.id, &corrupt))
}

/// The corrupt-archive signal for one record: `Some` only for an archived record whose terminal
/// evidence is `corrupt-history`. Locating the package and asking Git where its trusted bytes are
/// happens on that path alone, so an archive that authenticates costs nothing extra.
fn corrupt_archive_signal(
    root: &Path,
    record: &ChangeRecord,
    evidence: Option<&TerminalEvidenceSummary>,
) -> Option<CorruptArchive> {
    if record.state != ChangeState::Archived
        || evidence?.validity != TerminalEvidenceValidity::CorruptHistory
    {
        return None;
    }
    let archive_root = root.join(ARCHIVE_PATH);
    let package = find_change_dir(root, &record.id)
        .ok()
        .filter(|directory| directory.starts_with(&archive_root))
        .and_then(|directory| {
            directory
                .strip_prefix(root)
                .ok()
                .map(|relative| relative.to_string_lossy().replace('\\', "/"))
        });
    // Outside a work tree `git diff` silently becomes `--no-index`, compares a path named `HEAD`,
    // and exits 1 as if the package differed, so the repository is confirmed first.
    let Some(package) = package.filter(|_| git_repository_present(root).unwrap_or(false)) else {
        return Some(CorruptArchive::OutsidePackage);
    };
    let differs_from = |commit: &str| archive_package_differs_from(root, commit, &package);
    if differs_from("HEAD") {
        return Some(CorruptArchive::DiffersFromHead { package });
    }
    let state = format!("{package}/state.json");
    let archiving_commit = crate::git_utils::output_after_child_exits(
        Command::new("git")
            .args([
                "log",
                "-1",
                "--diff-filter=A",
                "--format=%H",
                "--",
                &literal_pathspec(&state),
            ])
            .current_dir(root),
    )
    .ok()
    .filter(|output| output.status.success())
    .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
    .filter(|commit| !commit.is_empty());
    // A package that still matches the commit that archived it is not what failed: restoring it
    // would change nothing and leave the next session blocked on the same verdict.
    match archiving_commit {
        Some(commit) if differs_from(&commit) => Some(CorruptArchive::DamageCommitted { package }),
        _ => Some(CorruptArchive::OutsidePackage),
    }
}

/// Whether the tracked content of `package` (relative to `root`) differs from `commit`, staged
/// or not. Inside a work tree, `git diff --quiet <commit> -- <package>` exits 1 exactly then. The
/// package is one literal path, so `*`, `?` and `[` in it match only that package (#929).
fn archive_package_differs_from(root: &Path, commit: &str, package: &str) -> bool {
    crate::git_utils::status_without_inherited_output(
        Command::new("git")
            .args(["diff", "--quiet", commit, "--", &literal_pathspec(package)])
            .current_dir(root),
    )
    .is_ok_and(|status| status.code() == Some(1))
}

/// `path` as one literal Git pathspec, relative to the directory Git runs in (#929).
fn literal_pathspec(path: &str) -> String {
    format!(":(literal){path}")
}

/// True when `git status` reports uncommitted changes under the change's `affected_paths`,
/// ignoring `.specsync/`: lifecycle evidence is uncommitted by design between `change review`
/// and `change finalize`, and counting it would report `conditional` at exactly the moment the
/// lifecycle wants the tree left alone. `None` outside a Git repository.
fn scoped_edits_uncommitted(root: &Path, record: &ChangeRecord) -> Option<bool> {
    let paths: Vec<&str> = record
        .affected_paths
        .iter()
        .map(String::as_str)
        .filter(|path| !path.starts_with(".specsync/"))
        .collect();
    if paths.is_empty() {
        return Some(false);
    }
    let mut args = vec!["status", "--porcelain", "--"];
    args.extend(paths);
    let output =
        crate::git_utils::output_after_child_exits(Command::new("git").args(&args).current_dir(root))
            .ok()?;
    if !output.status.success() {
        return None;
    }
    let listing = String::from_utf8_lossy(&output.stdout);
    Some(listing.lines().any(|line| {
        // `XY path` or `XY old -> new`; a quoted path is treated as an edit rather than parsed.
        let path = line.get(3..).unwrap_or("");
        let path = path.rsplit(" -> ").next().unwrap_or(path);
        !path.starts_with(".specsync/")
    }))
}

fn summarize_change_with_effective(
    root: &Path,
    record: &ChangeRecord,
    explicit_strict: bool,
    effective: Option<&EffectiveChangeDefinition>,
) -> ChangeSummary {
    let correction_valid = effective.is_some();
    let corrected_fields = effective
        .map(|definition| {
            definition
                .answers
                .iter()
                .filter(|(field, value)| record.answers.get(*field) != Some(*value))
                .map(|(field, value)| (field.clone(), value.clone()))
                .collect()
        })
        .unwrap_or_default();
    // The approval as the gates that consume it judge it: scope digest, and for an active change
    // the delta bodies it recorded too (REQ-change-111). `next_action` and the handoff branch on
    // this one value, so JSON next action, text next action and handoff cannot disagree.
    let ApprovalCurrency {
        current: approval_valid,
        changed_approved_deltas,
    } = approval_currency(root, record);
    let current_definition_digest = definition_digest(root, record).ok();
    let scope_expansion = if record.workflow_version >= 2 {
        load_approvals(root, record)
            .ok()
            .and_then(|ledger| {
                let (index, approval) = ledger
                    .approvals
                    .iter()
                    .enumerate()
                    .rfind(|(_, approval)| approval.gate == "definition")
                    .filter(|(index, _)| *index >= send_back_cancelled_prefix(&ledger))?;
                approval.approved_scope.clone().or_else(|| {
                    ledger
                        .scope_adoptions
                        .iter()
                        .find(|adoption| adoption.source_approval_index == index as u64)
                        .map(|adoption| adoption.adopted_scope.clone())
                })
            })
            .and_then(|approved| {
                approved_scope(root, record)
                    .ok()
                    .map(|current| scope_expansion(&approved, &current))
            })
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let artifacts_complete = validate_artifacts(root, record).is_ok();
    let incomplete_artifacts = effective
        .map(|definition| {
            definition
                .selected_artifacts
                .iter()
                .filter_map(|artifact| {
                    let relative = format!("{CHANGES_PATH}/{}/{}", record.id, artifact.file_name());
                    let path = root.join(&relative);
                    match crate::util::read_project_string(root, &path, crate::util::MAX_STATE_FILE_BYTES) {
                        Ok(content) if !artifact_is_incomplete(artifact, &content) => None,
                        _ => Some(relative),
                    }
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    // Only a verifying change has verification to be current; everywhere else the load is
    // skipped, as it was when this was a closure the match called lazily.
    let verification_current = record.state == ChangeState::Verifying
        && load_verification(root, record)
            .is_ok_and(|verification| verification_is_current(root, record, &verification));
    // A committed archive's review never matches the working tree again, so it reports `false`
    // without digesting the whole tree; only while its package is still uncommitted (the window
    // between `finalize` and its commit) is the full check needed (REQ-change-147).
    let scoped_review_current = if record.state == ChangeState::Archived
        && !archived_package_is_uncommitted(root, record)
    {
        false
    } else {
        load_scoped_review(root, record)
            .is_ok_and(|review| scoped_review_is_current(root, record, &review))
    };
    let routing = load_verification_routing(root).unwrap_or_default();
    let strict_validation_required =
        explicit_strict || change_requires_strict_validation(record, &routing);
    // Advertise the command that will actually run. `strict_validation_required`
    // still reports that this change touches a high-risk path and should be
    // checked with `--strict`, but only `--strict` on THIS invocation makes the
    // pass strict — naming it otherwise printed a command `verify_change` never
    // records as evidence, so status and `verification.json` disagreed.
    let verification_commands = vec![scoped_check_command(
        &scoped_spec_files(root, record, &crate::config::load_config(root)).filters,
        explicit_strict,
    )];
    let terminal_evidence = matches!(record.state, ChangeState::Accepted | ChangeState::Archived)
        .then(|| terminal_evidence_summary(root, record));
    // One signal feeds both the archived next action and the handoff, so the JSON cannot name a
    // restore while calling the same archive safe to leave (#880).
    let corrupt_archive = corrupt_archive_signal(root, record, terminal_evidence.as_ref());
    // Sequence-ledger freezes must outrank state-local next actions (including reopen /
    // finalize). Premature multi-id acknowledgements block change new/adopt project-wide.
    let sequence_freeze = sequence_ledger_freeze_next_action(root);
    // An invalid or overlapping `verification_ignored_paths` list refuses every verb that would
    // follow, and the boolean currency helpers above would hide it as stale verification, so it
    // is the one next action right after a sequence freeze (REQ-change-115).
    let verification_ignored = (record.state != ChangeState::Archived)
        .then(|| ensure_change_clear_of_verification_ignored(root, record));
    let upstream_archive = upstream_archive_of(root, record);
    let next_action = if let Some(remediation) = sequence_freeze.clone() {
        remediation
    } else if let Some(Err(error)) = &verification_ignored {
        verification_ignored_paths_next_action(error, &record.id)
    } else if let Some(upstream) = &upstream_archive {
        upstream_archive_message(&record.id, upstream)
    } else {
        match record.state {
            ChangeState::Retired => retirement_next_action(root, record),
            ChangeState::Draft if !next_questions_for(root, record).is_empty() => {
                // The command approve's refusal names for the same question
                // (REQ-cmd-change-answer-hint-001).
                match next_questions_for(root, record).first() {
                    Some(question) => format!(
                        "run {}",
                        answer_command_hint(&record.id, &question.id, &question.choices)
                    ),
                    None => format!(
                        "run `specsync change answer {} <question> \"<answer>\"`",
                        record.id
                    ),
                }
            }
            // Prefer completing selected artifacts over approve when interview is done
            // but TODO/empty stubs remain (sandbox #16).
            ChangeState::Draft if !artifacts_complete => {
                if incomplete_artifacts.is_empty() {
                    format!(
                        "complete selected artifacts, then run `specsync change status {}`",
                        record.id
                    )
                } else {
                    format!(
                        "complete {}, then run `specsync change status {}`",
                        incomplete_artifacts.join(", "),
                        record.id
                    )
                }
            }
            ChangeState::Draft => {
                format!("run `specsync change approve {} --actor <name>`", record.id)
            }
            ChangeState::Approved if !approval_valid => {
                format!("run `specsync change approve {} --actor <name>`", record.id)
            }
            ChangeState::Approved => {
                format!("run `specsync change check {} --commit`", record.id)
            }
            ChangeState::Implementing if !artifacts_complete => {
                format!(
                    "complete {}, then run `specsync change status {}`",
                    incomplete_artifacts.join(", "),
                    record.id
                )
            }
            ChangeState::Implementing if !approval_valid => {
                format!("run `specsync change approve {} --actor <name>`", record.id)
            }
            ChangeState::Implementing => {
                format!("run `specsync change check {} --commit`", record.id)
            }
            ChangeState::Verifying if !artifacts_complete => {
                format!(
                    "complete {}, then run `specsync change status {}`",
                    incomplete_artifacts.join(", "),
                    record.id
                )
            }
            ChangeState::Verifying if !approval_valid => {
                format!("run `specsync change approve {} --actor <name>`", record.id)
            }
            ChangeState::Verifying if record.workflow_version < 2 => {
                format!(
                    "run `specsync change verify {0}`, then `specsync change accept {0}`, then `specsync change archive {0}`",
                    record.id
                )
            }
            ChangeState::Verifying if !verification_current => {
                format!("run `specsync change check {} --commit`", record.id)
            }
            ChangeState::Verifying if !scoped_review_current => {
                format!(
                    "run `specsync change review {} --reviewer <human>` after the PR's scoped review passes",
                    record.id
                )
            }
            ChangeState::Verifying => {
                format!("run `specsync change finalize {}`", record.id)
            }
            ChangeState::Accepted if !correction_valid => format!(
                "restore `.specsync/changes/{}/corrections.json` from trusted history, then run `specsync change status {}`",
                record.id, record.id
            ),
            ChangeState::Accepted if record.workflow_version >= 2 => {
                format!("run `specsync change finalize {}`", record.id)
            }
            ChangeState::Accepted if ensure_closing_approval_valid(root, record).is_err() => {
                format!(
                    "run `specsync change reopen {} --actor <name> --reason <reason>`",
                    record.id
                )
            }
            ChangeState::Accepted
                if terminal_evidence.as_ref().is_some_and(|evidence| {
                    evidence.validity == TerminalEvidenceValidity::Stale
                }) =>
            {
                format!(
                    "run `specsync change reopen {} --actor <name> --reason <reason>`",
                    record.id
                )
            }
            ChangeState::Accepted => {
                format!("run `specsync change archive {}`", record.id)
            }
            ChangeState::Archived => match &corrupt_archive {
                Some(corrupt) => corrupt_archive_recovery(&record.id, corrupt),
                None => "merge the PR on GitHub if it is still open".into(),
            },
        }
    };
    // Checkbox state is outside every digest the currency helpers above compare, so an open task
    // never shows up as staleness. Name it before the step it would refuse (REQ-change-132).
    // A workflow-v2 change accepted by a finalization that stopped before the archive move is
    // told the same, so the retry it is pointed at does not refuse it unexplained.
    let next_action = match effective {
        Some(definition)
            if open_tasks_block(record)
                && sequence_freeze.is_none()
                && !matches!(verification_ignored, Some(Err(_)))
                && upstream_archive.is_none()
                && (record.state == ChangeState::Accepted || (approval_valid && artifacts_complete)) =>
        {
            match open_tasks_selected(root, &record.id, &definition.selected_artifacts) {
                Ok(open) if !open.is_empty() => format!(
                    "{}, then {next_action}",
                    open_tasks_sentence(&record.id, &open)
                ),
                _ => next_action,
            }
        }
        _ => next_action,
    };
    // Same priority as `next_action` above: a sequence freeze, then a verification_ignored_paths
    // refusal, outranks the upstream archive. `classify_handoff` reports the freeze and
    // `verification_ignored_handoff` the refusal (#908, #937).
    let upstream_handoff = upstream_archive
        .as_ref()
        .filter(|_| sequence_freeze.is_none() && !matches!(verification_ignored, Some(Err(_))));
    let handoff = if sequence_freeze.is_none() && matches!(verification_ignored, Some(Err(_))) {
        verification_ignored_handoff(&record.id)
    } else if let Some(upstream) = upstream_handoff {
        upstream_archive_handoff(&record.id, upstream)
    } else {
        classify_handoff(
        &record.id,
        &HandoffSignals {
            state: record.state,
            workflow_version: record.workflow_version,
            sequence_frozen: sequence_freeze.is_some(),
            open_questions: !next_questions_for(root, record).is_empty(),
            artifacts_complete,
            approval_valid,
            correction_valid,
            scoped_edits_uncommitted: matches!(
                record.state,
                ChangeState::Approved | ChangeState::Implementing | ChangeState::Verifying
            )
            .then(|| scoped_edits_uncommitted(root, record))
            .flatten(),
            verification_current,
            scoped_review_current,
            terminal_evidence_stale: terminal_evidence
                .as_ref()
                .is_some_and(|evidence| evidence.validity == TerminalEvidenceValidity::Stale)
                || (record.state == ChangeState::Accepted
                    && record.workflow_version < 2
                    && ensure_closing_approval_valid(root, record).is_err()),
            corrupt_archive,
        },
        )
    };
    let (provisional_coverage, provisional_coverage_warning) =
        match archived_provisional_coverage(root, record) {
            Ok(entries) => (entries, None),
            Err(warning) => (Vec::new(), Some(warning)),
        };
    ChangeSummary {
        id: record.id.clone(),
        title: record.title.clone(),
        state: record.state,
        approval_valid,
        definition_digest: current_definition_digest,
        scope_expansion,
        changed_approved_deltas,
        artifacts_complete,
        correction_valid,
        correction_count: record.correction_count as usize,
        corrected_fields,
        scoped_review_current,
        strict_validation_required,
        verification_commands,
        verification_ignored_paths: verification_ignored
            .and_then(Result::ok)
            .unwrap_or_default(),
        next_action,
        terminal_evidence,
        provisional_coverage,
        provisional_coverage_warning,
        handoff,
    }
}

fn policy_at_comparison_base(root: &Path) -> Result<Option<SddPolicy>, String> {
    // Fails closed with the rest of the roster readers. An empty list here does not
    // mean "no changes": it also meant "the roster could not be read", and that
    // silently selected a different pull-request diff base below.
    let records = list_changes_checked(root)?;
    let policy_changed_from_head = !is_ci_project(root)
        && crate::git_utils::status_without_inherited_output(
            Command::new("git")
                .args(["diff", "--quiet", "HEAD", "--", POLICY_PATH])
                .current_dir(root),
        )
        .is_ok_and(|status| !status.success());
    let comparison = if policy_changed_from_head {
        "HEAD".to_string()
    } else {
        pull_request_diff_base(root, &records)
    };
    let reference = comparison
        .split("...")
        .next()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| "unable to determine trusted SDD policy base".to_string())?;
    if git_output(root, &["rev-parse", "--verify", reference]).is_none() {
        if is_ci_project(root)
            && std::env::var("GITHUB_BASE_REF").is_ok_and(|value| !value.trim().is_empty())
        {
            return Err(format!(
                "unable to inspect trusted SDD policy base `{reference}`; check out full base history"
            ));
        }
        return Ok(None);
    }
    let policy_tree_path = git_repo_relative_path(root, POLICY_PATH)?;
    let object = format!("{reference}:{policy_tree_path}");
    let Some(content) = git_output_allow_empty(root, &["show", "--end-of-options", &object]) else {
        return Ok(None);
    };
    serde_json::from_str(&content)
        .map(Some)
        .map_err(|error| format!("invalid trusted SDD policy `{object}`: {error}"))
}

/// The policy that governs the policy-gated comparisons — `change audit --strict`'s report and
/// the meaningful-paths coverage blocker `change ship-status` shares with it (REQ-cmd-change-049):
/// the enabled comparison-base policy when the delivery moved the policy away from an enabled
/// base, else the current policy when it is enabled, else `None`. A branch does not leave the
/// comparison by disabling or weakening its own policy (Codex on #1149, the P2 threads on #1199):
/// the two gates select the policy through this one helper, so neither can read a policy the
/// other would reject.
fn governing_policy<'a>(
    current: Option<&'a SddPolicy>,
    base: Option<&'a SddPolicy>,
) -> Option<&'a SddPolicy> {
    if let Some(base) = base.filter(|policy| policy.enabled)
        && current != Some(base)
    {
        return Some(base);
    }
    current.filter(|policy| policy.enabled)
}

/// Whether SDD governs this branch for the project-level comparison `check --strict` shares with
/// `change audit` (REQ-cmd-check-004, REQ-change-archived-requirement-loss-001): the policy is
/// enabled in the working tree, or at the trusted comparison base `change audit` reads it from.
/// A branch does not leave the comparison by disabling or deleting its own policy (Codex on
/// #1149).
///
/// A base policy that cannot be read answers `false`. The comparison needs the same default ref,
/// so nothing it could have compared is skipped, and a project that never enabled SDD keeps its
/// result in a checkout without that ref. `change audit` reports the unreadable base itself.
pub(crate) fn sdd_enabled_here_or_at_comparison_base(root: &Path) -> bool {
    if load_policy(root).is_some_and(|policy| policy.enabled) {
        return true;
    }
    crate::git_utils::is_git_repo(root)
        && policy_at_comparison_base(root).is_ok_and(|policy| policy.is_some_and(|policy| policy.enabled))
}

/// Full lifecycle integrity including archived terminal evidence.
///
/// Product defaults (`change check`, `change audit`, `specsync check`) use
/// [`audit_project`] instead. This remains for unit/integration tests and any
/// intentional full historical walk.
#[cfg_attr(not(test), allow(dead_code))]
pub fn check_project(root: &Path) -> SddCheckReport {
    let _scope = ensure_change_read_scope(root);
    // Full integrity including archive terminal evidence — tests / rare callers.
    check_project_with_command_output(root, true)
}

/// Audit active change workspaces and living SDD policy/spec coherence.
///
/// Does **not** re-validate archived terminal evidence. Archives are history;
/// living truth is active workspaces plus specs/policy. The CLI reaches it through
/// [`audit_project_with_archives`].
#[cfg_attr(not(test), allow(dead_code))]
pub fn audit_project(root: &Path) -> SddCheckReport {
    let _scope = ensure_change_read_scope(root);
    finish_audit(root, check_project_with_command_output(root, false))
}

/// [`audit_project`], and with `archives` also every archived change's own workflow-version
/// history (REQ-change-124).
///
/// `change finalize` and `change archive` judge other archives from their own bytes only, so a
/// downgrade committed into another archive's history and hidden again by a later commit is
/// caught here, on demand, rather than re-walked on every finalize. Each failing archive is
/// reported by ID. The walk reuses the read-scope memo and the persistent history cache of
/// REQ-change-119 under their existing rules.
pub fn audit_project_with_archives(root: &Path, archives: bool) -> SddCheckReport {
    let _scope = ensure_change_read_scope(root);
    let mut report = check_project_with_command_output(root, false);
    if archives {
        for error in archived_workflow_history_errors(root) {
            if !report.errors.contains(&error) {
                report.enabled = true;
                report.errors.push(error);
            }
        }
        // REQ-change-167: an archive covered for now whose covering change was sent back or
        // closed is a warning, never an error.
        if let Ok(records) = list_all_changes_structural(root) {
            for record in records.values().filter(|record| record.state == ChangeState::Archived) {
                match archived_provisional_coverage_with_roster(root, record, Some(&records)) {
                    Ok(entries) => {
                        for warning in entries.into_iter().filter_map(|entry| entry.warning) {
                            report.warnings.push(format!("{}: {warning}", record.id));
                        }
                    }
                    Err(warning) => report.warnings.push(warning),
                }
            }
        }
    }
    finish_audit(root, report)
}

/// Living `requirements.md` files are part of project health even when SDD policy
/// is off. A merge that kept the same requirement ID twice is refused here and
/// named, the same way `specsync check` refuses it.
fn finish_audit(root: &Path, mut report: SddCheckReport) -> SddCheckReport {
    for error in crate::validator::duplicate_requirement_id_errors(root) {
        if !report.errors.contains(&error) {
            report.enabled = true;
            report.errors.push(error);
        }
    }
    // A retirement whose archive move is still pending keeps its record and
    // receipt under `.specsync/changes/`, and the combined active-and-archive
    // loader is the only other place retired custody is validated — so without
    // this pass the default active-only audit would green-light a tampered
    // pending receipt. Completed archive custody stays behind `--archives`.
    if let Ok(records) = list_changes_checked(root) {
        for record in records
            .iter()
            .filter(|record| record.state == ChangeState::Retired)
        {
            if let Err(error) = validate_retirement(root, record) {
                let error = format!(
                    "active retired change `{}` failed retirement custody validation: {error}",
                    record.id
                );
                if !report.errors.contains(&error) {
                    report.enabled = true;
                    report.errors.push(error);
                }
            }
        }
    }
    report
}

/// The workflow-version history failures of every change under the archive, each naming its
/// change, or the one error that kept the archive from being read.
fn archived_workflow_history_errors(root: &Path) -> Vec<String> {
    let active: BTreeSet<String> = match list_changes_checked(root) {
        Ok(records) => records.into_iter().map(|record| record.id).collect(),
        Err(error) => return vec![error],
    };
    let records = match list_all_changes_structural(root) {
        Ok(records) => records,
        Err(error) => return vec![error],
    };
    if let Ok(entries) = crate::util::read_project_dir_entries(root, &root.join(ARCHIVE_PATH)) {
        let entries: Vec<std::io::Result<crate::util::ProjectDirEntry>> = entries.collect();
        prefetch_archived_workflow_histories(root, &entries);
    }
    records
        .values()
        .filter(|record| !active.contains(&record.id))
        .filter_map(|record| {
            validate_workflow_version_history(root, record).err().map(|error| {
                format!(
                    "archived change `{}` failed workflow-version history validation: {error}",
                    record.id
                )
            })
        })
        .collect()
}

/// Policy coverage survives same-PR finalization only for an authenticated new
/// delivery archive whose signed policy entry still matches the living file.
fn delivery_policy_is_covered(
    root: &Path,
    records: &[ChangeRecord],
    cache: &mut ArchivedIntegrityCache,
) -> Result<bool, String> {
    if records.iter().any(|record| record_covers_path(record, POLICY_PATH)) {
        return Ok(true);
    }
    let base = pull_request_diff_base(root, records);
    let base_commit = comparison_base_commit(root, &base)
        .ok_or_else(|| "unable to resolve policy delivery base".to_string())?;
    let mut changed: BTreeSet<String> = git_output_allow_empty(
        root,
        &["diff", "--name-only", "--relative", "--end-of-options", &base],
    )
        .ok_or_else(|| "unable to inspect policy delivery paths".to_string())?
        .lines()
        .map(str::to_string)
        .collect();
    if !is_ci_project(root) {
        for command in [
            vec!["diff", "--name-only", "--relative"],
            vec!["diff", "--cached", "--name-only", "--relative"],
            vec!["ls-files", "--others", "--exclude-standard"],
        ] {
            let paths = git_output_allow_empty(root, &command)
                .ok_or_else(|| "unable to inspect local policy delivery paths".to_string())?;
            changed.extend(paths.lines().map(str::to_string));
        }
    }
    let candidates: Vec<_> = archived_records_in_delivery(root, &changed)?
        .into_iter()
        .filter(|record| record_covers_path(record, POLICY_PATH))
        .collect();
    if candidates.is_empty() {
        return Ok(false);
    }
    // Compare identities from the immutable base roster, not directory names:
    // moving a historical package must never create new policy authority.
    // Only state identities are read here; unrelated closing evidence is not audited.
    let archive_root = git_repo_relative_path(root, ARCHIVE_PATH)?;
    let paths = git_output_allow_empty(root, &[
        "ls-tree", "--full-tree", "-r", "--name-only", "-z", &base_commit,
        "--", &format!(":(literal){archive_root}/"),
    ]).ok_or_else(|| "unable to inspect base policy archive roster".to_string())?;
    let mut historical_ids = BTreeSet::new();
    for path in paths.split('\0').filter(|path| path.ends_with("/state.json")) {
        let content = git_output_allow_empty(root, &["show", &format!("{base_commit}:{path}")])
            .ok_or_else(|| format!("unable to read base policy archive state {path}"))?;
        let record: serde_json::Value = serde_json::from_str(&content)
            .map_err(|error| format!("invalid base policy archive state {path}: {error}"))?;
        let id = record.get("id").and_then(serde_json::Value::as_str)
            .ok_or_else(|| format!("missing base policy archive identity {path}"))?;
        historical_ids.insert(id.to_string());
    }
    let mut mismatches = Vec::new();
    for archived in candidates {
        if historical_ids.contains(&archived.id) {
            continue;
        }
        validate_archived_integrity_with_cache(root, &archived, cache)
            .map_err(|error| format!("{}: {error}", archived.id))?;
        let signed = resolved_acceptance_manifest(root, &archived)?;
        let Some(accepted) = signed.entries.iter().find(|entry| entry.path == POLICY_PATH) else {
            return Err(format!("{}: signed policy acceptance entry is missing", archived.id));
        };
        let mut projection = archived.clone();
        projection.affected_specs.clear();
        projection.affected_paths = vec![POLICY_PATH.to_string()];
        let current = acceptance_manifest_with_signed_owners(root, &projection, &[], &signed)?;
        if current.entries.iter().any(|entry| entry == accepted) {
            return Ok(true);
        }
        mismatches.push(format!("{}: current policy differs from its authenticated acceptance entry", archived.id));
    }
    if !mismatches.is_empty() {
        return Err(mismatches.join("; "));
    }
    Ok(false)
}

fn check_project_with_command_output(
    root: &Path,
    include_archive_integrity: bool,
) -> SddCheckReport {
    if let Some(error) = crate::verification_recursion_error() {
        return SddCheckReport {
            enabled: true,
            errors: vec![error],
            ..SddCheckReport::default()
        };
    }
    let current_policy = match load_policy_checked(root) {
        Ok(policy) => policy,
        Err(error) => {
            return SddCheckReport {
                enabled: true,
                errors: vec![error],
                ..SddCheckReport::default()
            };
        }
    };
    let base_policy = match policy_at_comparison_base(root) {
        Ok(policy) => policy,
        Err(error) => {
            return SddCheckReport {
                enabled: true,
                errors: vec![error],
                ..SddCheckReport::default()
            };
        }
    };
    let is_versioned_sdd = current_policy.is_some()
        || base_policy.is_some()
        || root.join(".specsync/version").exists()
        || root.join(WORKFLOW_V2_BASELINE_PATH).exists()
        || root.join(CHANGES_PATH).is_dir()
        || root.join(ARCHIVE_PATH).is_dir()
        || git_repo_relative_path(root, POLICY_PATH)
            .ok()
            .and_then(|path| git_output(root, &["ls-tree", "--name-only", "HEAD", "--", path.as_str()]))
            .is_some();
    if !is_versioned_sdd {
        return SddCheckReport::default();
    }
    let records = match list_changes_checked(root) {
        Ok(records) => records,
        Err(error) => {
            return SddCheckReport {
                enabled: true,
                errors: vec![error],
                ..SddCheckReport::default()
            };
        }
    };
    let all_records = if include_archive_integrity {
        match list_all_changes_checked(root) {
            Ok(records) => records,
            Err(error) => {
                return SddCheckReport {
                    enabled: true,
                    errors: vec![error],
                    ..SddCheckReport::default()
                };
            }
        }
    } else {
        // Active-only audit: skip loading archives entirely.
        records
            .iter()
            .cloned()
            .map(|record| (record.id.clone(), record))
            .collect()
    };
    let (terminal_evidence, mut archived_integrity_cache) = if include_archive_integrity {
        terminal_evidence_results_with_records(root, &all_records, &all_records)
    } else {
        // Only evaluate terminal evidence for active accepted/archived-in-flight records.
        let active_terminal: BTreeMap<_, _> = records
            .iter()
            .filter(|record| matches!(record.state, ChangeState::Accepted | ChangeState::Archived))
            .cloned()
            .map(|record| (record.id.clone(), record))
            .collect();
        if active_terminal.is_empty() {
            (Vec::new(), Default::default())
        } else {
            // An active terminal record is judged against every change that could cover its
            // inputs, and a finalized successor is an archive. Archives are loaded here only as
            // candidates -- none of them is evaluated, and only one declaring a matching
            // obligation is ever authenticated -- and only when there is an active terminal
            // record to judge, so the empty common case still loads none.
            match list_all_changes_checked(root) {
                Ok(successors) => {
                    terminal_evidence_results_with_records(root, &active_terminal, &successors)
                }
                Err(error) => {
                    return SddCheckReport {
                        enabled: true,
                        errors: vec![error],
                        ..SddCheckReport::default()
                    };
                }
            }
        }
    };
    let mut report = SddCheckReport {
        enabled: true,
        // User-facing counts reflect the scope actually audited.
        checked_changes: if include_archive_integrity {
            all_records.len()
        } else {
            records.len()
        },
        terminal_evidence,
        ..SddCheckReport::default()
    };
    // CHANGE-12.c: a send-back any commit held cannot be deleted later, active or archived.
    report
        .errors
        .extend(send_back_history_errors(root, all_records.values()));
    // Codex P2 on #1199: the governing policy is selected by `governing_policy`, the same helper
    // the ship-status coverage blocker reads — the enabled base policy when the delivery moved
    // away from an enabled base, else the current policy when it is enabled. A branch does not
    // leave the comparison by disabling or weakening its own policy.
    let Some(policy) = governing_policy(current_policy.as_ref(), base_policy.as_ref()) else {
        if current_policy.is_none() {
            // Active workspaces exist without a policy file: keep list-load results
            // (corrupt/ineligible changes already failed above) and skip policy-gated checks.
            return report;
        }
        // Explicitly disabled policy: do not treat SDD as enabled.
        return SddCheckReport::default();
    };
    // A committed policy change away from an enabled base must itself be covered by a
    // same-delivery change; the audit's words, unchanged.
    if let Some(base) = base_policy.as_ref().filter(|policy| policy.enabled)
        && current_policy.as_ref() != Some(base)
    {
        match delivery_policy_is_covered(root, &records, &mut archived_integrity_cache) {
            Ok(true) => {}
            Ok(false) => report.errors.push(
                "committed SDD policy changed without an implementing, verifying, accepted, or authenticated same-delivery archived change covering `.specsync/sdd.json`"
                    .into(),
            ),
            Err(error) => report.errors.push(format!(
                "committed SDD policy archive coverage is invalid: {error}"
            )),
        }
    }
    if let Err(error) = validate_change_sequences(root) {
        return SddCheckReport {
            enabled: true,
            errors: vec![error],
            ..SddCheckReport::default()
        };
    }
    if records.is_empty() {
        match project_lost_requirements(root, "specsync change audit") {
            Ok(Some(note)) => report.warnings.push(note),
            Ok(None) => {}
            Err(error) => report.errors.push(error),
        }
    }
    // Issue #825: an invalid `verification_ignored_paths` list is an invalid policy, and an entry
    // overlapping an active change's declared paths refuses that change (REQ-change-115).
    match validated_verification_ignored_paths(root) {
        Err(error) => report.errors.push(error),
        Ok(entries) => {
            for record in records
                .iter()
                .filter(|record| record.state != ChangeState::Archived)
            {
                if let Err(error) = ensure_affected_paths_clear_of_verification_ignored(
                    &entries,
                    &record.affected_paths,
                    Some(&record.id),
                ) {
                    report.errors.push(format!("{}: {error}", record.id));
                }
            }
        }
    }
    for record in &records {
        if let Err(error) = validate_definition(root, record) {
            report.errors.push(format!("{}: {error}", record.id));
        }
        if matches!(
            record.state,
            ChangeState::Approved | ChangeState::Implementing | ChangeState::Verifying
        ) {
            let approval = ensure_definition_approval_valid(root, record);
            if let Err(error) = &approval {
                report.errors.push(format!("{}: {error}", record.id));
            }
            let delta_files = validate_delta_files(root, record);
            if let Err(error) = &delta_files {
                report.errors.push(format!("{}: {error}", record.id));
            }
            // The refusal `change check` gives a delta item that targets the frozen `## Change
            // Log` (REQ-change-159), asked where check asks it: once the scope and the delta files
            // hold, and before the bodies and bases (REQ-change-170, #1090).
            if approval.is_ok()
                && delta_files.is_ok()
                && let Err(error) = refuse_change_log_delta_items(root, record)
            {
                report.errors.push(format!("{}: {error}", record.id));
            } else if approval.is_ok()
                && delta_files.is_ok()
                && let Err(error) = ensure_approved_delta_bodies_unchanged(root, record)
            {
                // The refusal `change check` gives for a delta body edited after approval
                // (REQ-change-111), asked in its order.
                report.errors.push(format!("{}: {error}", record.id));
            } else if approval.is_ok()
                && delta_files.is_ok()
                && let Err(error) = ensure_approved_delta_bases_current(root, record)
            {
                // The refusal `change check` gives for a body approved over canonical text
                // that has since moved (#843), asked only once the body itself is intact.
                report.errors.push(format!("{}: {error}", record.id));
            } else if approval.is_ok()
                && delta_files.is_ok()
                && let Err(error) = ensure_normative_text_kept(root, record, None)
            {
                // The refusal `change check` gives when the approved body would drop a SHALL
                // sentence or an acceptance-criterion bullet (REQ-change-normative-loss-001).
                // Asked only after the base guard, so a moved block keeps that refusal.
                report.errors.push(format!("{}: {error}", record.id));
            }
            // The refusal `change check` gives a branch that lost a canonical requirement
            // (#1081, REQ-change-169), asked whatever this change's own checks say: an approval
            // or delta that cannot be read accounts for no removal (REQ-change-176, #1116).
            if let Err(error) = ensure_no_lost_requirements(root, record) {
                report.errors.push(format!("{}: {error}", record.id));
            }
        }
        // A draft, and an accepted change whose workspace is still active, are active changes too
        // ("for each active change"): an accepted one's retried finalization refuses the same
        // loss, and a draft's own delta accounts for no removal (Codex on #1108, both rounds).
        if matches!(record.state, ChangeState::Draft | ChangeState::Accepted)
            && change_dir(root, &record.id).is_dir()
            && let Err(error) = ensure_no_lost_requirements(root, record)
        {
            report.errors.push(format!("{}: {error}", record.id));
        }
        if let Err(error) = ensure_no_delta_conflicts(root, record) {
            report.errors.push(format!("{}: {error}", record.id));
        }
        if matches!(
            record.state,
            ChangeState::Implementing | ChangeState::Verifying
        ) && let Err(error) = ensure_dependencies_satisfied(root, record)
        {
            report.errors.push(format!("{}: {error}", record.id));
        }
        // A changed input an in-flight later change declares is covered until that change is
        // accepted: a warning naming it, not an error (#657).
        if record.state == ChangeState::Accepted
            && let Some(evidence) = report
                .terminal_evidence
                .iter()
                .find(|evidence| evidence.id == record.id)
            && evidence.evidence.validity == TerminalEvidenceValidity::ProvisionallyCovered
        {
            let warning = format!(
                "{}: {}",
                record.id,
                evidence.evidence.reason.as_deref().unwrap_or("covered for now")
            );
            report.warnings.push(warning);
        }
        if record.state == ChangeState::Accepted
            && let Some(evidence) = report
                .terminal_evidence
                .iter()
                .find(|evidence| evidence.id == record.id)
            && evidence.evidence.validity == TerminalEvidenceValidity::Stale
        {
            report.errors.push(format!(
                "{}: accepted change verification is stale for current delivery inputs: {}",
                record.id,
                evidence
                    .evidence
                    .reason
                    .as_deref()
                    .unwrap_or("unknown reason")
            ));
        }
        if record.canonical_applied
            && matches!(
                record.state,
                ChangeState::Implementing | ChangeState::Verifying
            )
            && let Err(error) = ensure_reopened_definition_unchanged(root, record)
        {
            report.errors.push(format!("{}: {error}", record.id));
        }
        if let Err(error) = ensure_no_sequence_collision(root, record) {
            report.errors.push(error);
        }
        for dependency in &record.dependencies {
            if dependency_reaches(root, dependency, &record.id, &mut BTreeSet::new()) {
                report.errors.push(format!(
                    "{}: change dependency cycle through `{dependency}`",
                    record.id
                ));
            }
        }
    }
    if include_archive_integrity {
        let mut shared_legacy_error_reported = false;
        for record in all_records
            .values()
            .filter(|record| record.state == ChangeState::Archived)
        {
            if let Err(error) =
                validate_archived_integrity_with_cache(root, record, &mut archived_integrity_cache)
            {
                let is_shared_legacy_error = archived_integrity_cache
                    .legacy
                    .as_ref()
                    .and_then(|result| result.as_ref().err())
                    == Some(&error);
                if is_shared_legacy_error {
                    if !shared_legacy_error_reported {
                        report.errors.push(format!(
                            "legacy archive baseline historical integrity is invalid: {error}"
                        ));
                        shared_legacy_error_reported = true;
                    }
                } else {
                    report.errors.push(format!(
                        "{}: archived change historical integrity is invalid: {error}",
                        record.id
                    ));
                }
            }
        }
    }
    let effective = validate_effective_contracts(root, &records);
    report.warnings.extend(effective.suppressions);
    report.errors.extend(effective.errors);
    let verifying_project_digest = if records
        .iter()
        .any(|record| record.state == ChangeState::Verifying)
    {
        Some(project_input_digest(root))
    } else {
        None
    };
    let mut project_digest_error_reported = false;
    for record in &records {
        if matches!(
            record.state,
            ChangeState::Implementing | ChangeState::Verifying
        ) {
            match collect_requirement_ids(root, record) {
                Ok(ids) => {
                    let missing = requirement_evidence_missing(root, record, &ids);
                    if !missing.is_empty() {
                        report.errors.push(format!(
                            "{}: requirement evidence missing for {}",
                            record.id,
                            missing.join(", ")
                        ));
                    }
                }
                Err(error) => report.errors.push(format!("{}: {error}", record.id)),
            }
        }
        if record.state == ChangeState::Verifying {
            match load_verification(root, record) {
                Ok(evidence) => {
                    if !evidence.passed {
                        report.errors.push(format!(
                            "{}: latest verification evidence failed",
                            record.id
                        ));
                    } else if let Some(result) = &verifying_project_digest {
                        match result {
                            Ok(project_digest) => {
                                if verification_is_current_checked_with_project_digest(
                                    root,
                                    record,
                                    &evidence,
                                    project_digest,
                                )
                                .is_err()
                                {
                                    report.errors.push(format!(
                                        "{}: verification evidence is stale for the current commit or contract",
                                        record.id
                                    ));
                                }
                            }
                            Err(error) if !project_digest_error_reported => {
                                report.errors.push(format!(
                                    "failed to capture shared verification project inputs: {error}"
                                ));
                                project_digest_error_reported = true;
                            }
                            Err(_) => {}
                        }
                    }
                }
                Err(error) => report.errors.push(format!("{}: {error}", record.id)),
            }
        }
    }
    if policy.require_change_for_meaningful_files {
        match uncovered_meaningful_paths(root, policy, &records) {
            Ok(paths) => {
                if !paths.is_empty() {
                    report.errors.push(uncovered_paths_error(policy, &paths));
                }
            }
            Err(error) => report.errors.push(error),
        }
    }
    report
}

pub fn adopt(root: &Path, dry_run: bool, source: Option<&str>) -> Result<Vec<String>, String> {
    let mut actions = Vec::new();
    // Read outside the lock only to phrase the action line; the authoritative
    // read that decides what is written happens under the lock below. A policy
    // that does not parse is reported as work to do rather than as "already on",
    // and the locked read then fails closed on it instead of overwriting it.
    actions.push(match load_policy_checked(root) {
        Ok(Some(policy)) if policy.enabled => {
            format!("SDD policy is already enabled at {POLICY_PATH}")
        }
        _ => format!("enable SDD policy at {POLICY_PATH}"),
    });
    actions.push(
        "adopt the workflow-v2 baseline for new changes while preserving workflow-v1 evidence"
            .into(),
    );
    let requirement_proposals = requirement_id_proposals(root);
    let detected = source
        .map(str::to_string)
        .or_else(|| detect_foreign_source(root));
    if let Some(source) = detected.as_deref() {
        actions.push(format!(
            "import active and canonical artifacts from {source}"
        ));
    }
    actions.push(format!(
        "propose stable requirement IDs for {} canonical companion(s)",
        requirement_proposals.len()
    ));
    actions.push("preserve existing companion files without making them mandatory".into());
    if dry_run {
        // Preview uses the same read-only checks and bounded reads as adoption (#432).
        // Discard each prepared file as it is produced.
        if let Some(source) = detected.as_deref() {
            validate_foreign_import(root, source)?;
            prepare_foreign_import(root, source, |_, _| {})?;
        }
        return Ok(actions);
    }
    let _lock = acquire_project_lock(root)?;
    validate_change_sequences(root)?;
    if let Some(source) = detected.as_deref() {
        validate_foreign_import(root, source)?;
    }
    let baseline_candidate = prepare_workflow_v2_adoption_candidate(root)?;
    let existing_bootstrap = crate::util::read_project_string(root, &root.join(".specsync/adoption-report.json"), crate::util::MAX_STATE_FILE_BYTES)
        .ok()
        .and_then(|content| serde_json::from_str::<serde_json::Value>(&content).ok())
        .and_then(|value| value.get("bootstrap_policy").cloned());
    // `adopt` is the on-switch. `init` writes the policy OFF, so deciding from
    // mere file existence made adoption a no-op on every project that had run
    // `init` — which is every project the hint is printed to.
    //
    // Read through `load_policy_checked` rather than `Path::exists`: a policy
    // that does not parse must fail closed here, not be silently replaced by a
    // fresh default that discards whatever the author had written.
    //
    // Only `enabled` moves. `require_change_for_meaningful_files` is left where
    // the author left it: turning path coverage on here would revoke this file's
    // own bootstrap exemption (its digest pins `enabled`) and demand an active
    // change covering `.specsync/sdd.json` on the very next check.
    let policy_content = match load_policy_checked(root)? {
        None => Some(json_content(&SddPolicy {
            enabled: true,
            ..default_policy(root, detect_verification_commands(root))
        })?),
        Some(policy) if !policy.enabled => Some(json_content(&SddPolicy {
            enabled: true,
            ..policy
        })?),
        // Already adopted: idempotent, and the author's policy is not rewritten.
        Some(_) => None,
    };
    let bootstrap_policy = match policy_content.as_deref() {
        // Re-pin over the bytes actually being written. `bootstrap_digest`
        // covers `enabled`, so a flip that kept the old digest would silently
        // revoke the exemption `init` recorded.
        Some(content) => adoption_bootstrap_record_for_content(root, content.as_bytes())?,
        None => existing_bootstrap,
    };
    let baseline_content = baseline_candidate
        .as_ref()
        .map(|candidate| json_content(&candidate.baseline))
        .transpose()?;
    let mut prepared = Vec::new();
    if let Some(policy_content) = policy_content {
        prepared.push((root.join(POLICY_PATH), policy_content));
    }
    if let Some(source) = detected.as_deref() {
        prepare_foreign_import(root, source, |path, content| prepared.push((path, content)))?;
    }
    prepared.push((
        root.join(".specsync/adoption-report.json"),
        json_content(&serde_json::json!({
            "requirements_needing_ids": requirement_proposals,
            "generated_at": now(),
            "bootstrap_policy": bootstrap_policy,
        }))?,
    ));
    if let Some(baseline_content) = baseline_content {
        prepared.push((root.join(WORKFLOW_V2_BASELINE_PATH), baseline_content));
    }
    // Only REFRESH a record that already exists — never create one here.
    // `adopt` on a project that never ran `init` is exempted by the adoption
    // report alone, and that report is deliberately the single authority for a
    // policy adoption created (`adoption_bootstrap_covers_only_the_original_policy`).
    // Writing a second, independent exemption would mean tampering with the
    // report no longer revokes anything.
    let refresh_bootstrap = root.join(BOOTSTRAP_RECORD_PATH).is_file()
        && prepared
            .iter()
            .any(|(path, _)| path == &root.join(POLICY_PATH));
    if let Some(candidate) = baseline_candidate {
        write_prepared_files_checked(root, &prepared, || {
            validate_workflow_v2_adoption_git_snapshot(root, &candidate.git_snapshot)
        })?;
    } else {
        write_prepared_files(root, &prepared)?;
    }
    // `init` recorded a digest over the policy it wrote with SDD off. Flipping
    // `enabled` invalidates it, and a stale bootstrap record does not fail — it
    // silently stops exempting the file it was written to exempt. Re-pin here so
    // the exemption survives adoption. A repository with no HEAD has no coverage
    // gate to exempt from and returns early.
    if refresh_bootstrap {
        record_bootstrap_paths(root)?;
    }
    Ok(actions)
}

fn adoption_bootstrap_record_for_content(
    root: &Path,
    content: &[u8],
) -> Result<Option<serde_json::Value>, String> {
    let Some(base_commit) = git_output(root, &["rev-parse", "--verify", "HEAD"]) else {
        return Ok(None);
    };
    Ok(Some(serde_json::json!({
        "path": POLICY_PATH,
        "digest": bootstrap_digest(POLICY_PATH, content),
        "base_commit": base_commit,
    })))
}

/// Record the protected SDD files this bootstrap just created.
///
/// `specsync init` writes `.specsync/config.toml`, `.specsync/version`, and
/// `.specsync/sdd.json`. All three are protected SDD paths, so the first commit
/// after initialization used to land as uncovered meaningful delivery — a gate
/// no change workspace could have satisfied, because none existed when the
/// files were written. Recording them here lets the coverage gate recognize
/// spec-sync's own output without weakening the guard on later edits.
pub fn record_bootstrap_paths(root: &Path) -> Result<(), String> {
    let Some(base_commit) = git_output(root, &["rev-parse", "--verify", "HEAD"]) else {
        // Without Git evidence the coverage gate is disabled anyway
        // (see `default_policy`), so there is nothing to exempt.
        return Ok(());
    };
    let mut paths = Vec::new();
    for candidate in BOOTSTRAP_RECORD_CANDIDATES {
        let Ok(content) = crate::util::read_project_bytes(root, &root.join(candidate), crate::util::MAX_PROJECT_INPUT_BYTES) else {
            continue;
        };
        paths.push(serde_json::json!({
            "path": candidate,
            "digest": bootstrap_digest(candidate, &content),
        }));
    }
    if paths.is_empty() {
        return Ok(());
    }
    write_record_json(
        root,
        &root.join(BOOTSTRAP_RECORD_PATH),
        &serde_json::json!({
            "version": 1,
            "created_at": now(),
            "base_commit": base_commit,
            "paths": paths,
        }),
    )
}

/// Protected SDD paths a bootstrap record exempts from lifecycle path coverage.
///
/// The exemption is deliberately hard to forge. A recorded path is honored only
/// when all four hold:
///
/// 1. it is a protected SDD path — a record can never exempt product source;
/// 2. it is absent at the delivery comparison base, so a *modification* of an
///    already-tracked policy file is never exempt, only its creation;
/// 3. the recorded base commit is a real ancestor of `HEAD`; and
/// 4. the file still hashes to the digest recorded when spec-sync wrote it
///    (see [`bootstrap_digest`] for what the policy digest covers).
///
/// Editing a bootstrapped file therefore revokes its own exemption and the
/// normal change workflow applies from that point on.
fn bootstrap_exempt_paths(root: &Path, comparison_base: &str) -> BTreeSet<String> {
    let mut exempt = BTreeSet::new();
    let records = bootstrap_records(root);
    if records.is_empty() {
        return exempt;
    }
    let Some(base_commit) = comparison_base_commit(root, comparison_base) else {
        return exempt;
    };
    for record in records {
        if !is_protected_sdd_path(&record.path) {
            continue;
        }
        if !commit_is_ancestor_of_head(root, &record.base_commit) {
            continue;
        }
        if !project_path_is_absent_at(root, &base_commit, &record.path) {
            continue;
        }
        if !project_path_matches_digest(root, &record.path, &record.digest) {
            continue;
        }
        exempt.insert(record.path);
    }
    exempt
}

struct BootstrapRecord {
    path: String,
    digest: String,
    base_commit: String,
}

/// Bootstrap records written by `specsync init` and by `change adopt`.
///
/// Adoption keeps its original single-path `bootstrap_policy` shape so reports
/// written by earlier versions keep covering the policy they created.
fn bootstrap_records(root: &Path) -> Vec<BootstrapRecord> {
    let mut records = Vec::new();
    if let Some(report) = read_json_value(root, ".specsync/adoption-report.json")
        && let Some(bootstrap) = report.get("bootstrap_policy")
        && let Some(record) = bootstrap_record_entry(bootstrap, bootstrap)
    {
        records.push(record);
    }
    if let Some(report) = read_json_value(root, BOOTSTRAP_RECORD_PATH)
        && let Some(entries) = report.get("paths").and_then(serde_json::Value::as_array)
    {
        records.extend(
            entries
                .iter()
                .filter_map(|entry| bootstrap_record_entry(entry, &report)),
        );
    }
    records
}

fn bootstrap_record_entry(
    entry: &serde_json::Value,
    base_source: &serde_json::Value,
) -> Option<BootstrapRecord> {
    Some(BootstrapRecord {
        path: entry.get("path")?.as_str()?.to_string(),
        digest: entry.get("digest")?.as_str()?.to_string(),
        base_commit: base_source.get("base_commit")?.as_str()?.to_string(),
    })
}

fn read_json_value(root: &Path, relative: &str) -> Option<serde_json::Value> {
    let content = crate::util::read_project_string(root, &root.join(relative), crate::util::MAX_STATE_FILE_BYTES).ok()?;
    serde_json::from_str(&content).ok()
}

/// Resolve the single commit a delivery is compared against.
///
/// [`pull_request_diff_base`] yields either a `<ref>...HEAD` range or a bare
/// commit; both reduce to the merge base with `HEAD`.
fn comparison_base_commit(root: &Path, comparison_base: &str) -> Option<String> {
    let left = comparison_base
        .split("...")
        .next()
        .filter(|value| !value.is_empty())
        .unwrap_or(comparison_base);
    git_output(root, &["merge-base", "--end-of-options", left, "HEAD"]).or_else(|| {
        git_output(
            root,
            &["rev-parse", "--verify", &format!("{left}^{{commit}}")],
        )
    })
}

/// The lesson bundle adds no en or em dash of its own (#827). These live beside
/// `write_lesson_bundle` so the tests stay inside the change's declared paths.
#[cfg(test)]
mod lesson_bundle_dash_tests {
    use super::*;
    use tempfile::TempDir;

    /// A record and archive for the lesson-bundle tests (#827). `dash` is spliced into the
    /// user-supplied title, one acceptance criterion, one affected path, the recorded verification
    /// command and the `context.md` body, so an empty `dash` gives a bundle whose inputs hold none.
    fn lesson_bundle_for(root: &Path, dash: &str) -> (String, String) {
        let mut record = create_change(
            root,
            CreateChangeRequest {
                description: "note a constraint for auth".into(),
                kind: ChangeKind::BugFix,
                affected_specs: vec!["auth".into()],
                affected_paths: vec!["src/lib.rs".into()],
                requested_artifacts: Vec::new(),
                no_spec_change: true,
                rationale: Some("The note does not move a contract".into()),
            },
        )
        .unwrap();
        record.title = format!("Fix the retry budget{dash}");
        record.acceptance_criteria = vec![
            format!("The retry budget is enforced{dash}"),
            "A second criterion".into(),
        ];
        record.affected_specs = vec!["auth".into()];
        record.affected_paths = vec![format!("src/auth{dash}.rs"), "src/lib.rs".into()];
        save_change(root, &record).unwrap();
        let verification = VerificationRecord {
            timestamp: now(),
            commit: Some("abc123".into()),
            contract_digest: "digest".into(),
            execution_digest: None,
            workspace_digest: String::new(),
            acceptance_input_digest: None,
            acceptance_manifest: None,
            semantic_succession: None,
            passed: true,
            commands: vec![CommandEvidence {
                command: format!("cargo test auth{dash}"),
                success: true,
                exit_code: Some(0),
                output: None,
            }],
            requirement_ids: Vec::new(),
            refusal: None,
        };
        write_record_json(
            root,
            &change_dir(root, &record.id).join("verification.json"),
            &verification,
        )
        .unwrap();
        let archive = root.join("bundle");
        fs::create_dir_all(&archive).unwrap();
        fs::write(
            archive.join("context.md"),
            format!("---\nchange: x\n---\n\n# Context\n\nThe budget was wrong{dash}.\n"),
        )
        .unwrap();
        fs::write(
            archive.join("design.md"),
            "---\nchange: x\n---\n\n# Design\n\nCount attempts.\n",
        )
        .unwrap();
        fs::write(
            archive.join("testing.md"),
            "---\nchange: x\n---\n\n# Testing\n\nA unit test.\n",
        )
        .unwrap();
        write_lesson_bundle(root, &record, &archive).unwrap();
        let bundle = fs::read_to_string(archive.join(LESSON_BUNDLE_FILE)).unwrap();
        (record.id, bundle)
    }

    // DISCRIMINATOR for REQ-change-116.
    #[test]
    fn lesson_bundle_heading_uses_a_colon_and_adds_no_dash() {
        let temp = TempDir::new().unwrap();
        let (id, bundle) = lesson_bundle_for(temp.path(), "");
        assert!(
            bundle.starts_with(&format!("# Lesson bundle: {id}\n\n")),
            "{bundle}"
        );
        assert!(bundle.contains("cargo test auth"), "{bundle}");
        assert!(bundle.contains("Count attempts."), "{bundle}");
        assert!(bundle.contains("A unit test."), "{bundle}");
        assert!(
            !bundle.contains('\u{2013}') && !bundle.contains('\u{2014}'),
            "{bundle}"
        );
    }

    // DISCRIMINATOR for REQ-change-116: user text is copied verbatim and the bundle adds no dash.
    #[test]
    fn lesson_bundle_copies_user_record_text_verbatim() {
        let temp = TempDir::new().unwrap();
        let dash = " \u{2014} note";
        let (_, bundle) = lesson_bundle_for(temp.path(), dash);
        for copied in [
            format!("Fix the retry budget{dash}"),
            format!("The retry budget is enforced{dash}"),
            format!("src/auth{dash}.rs"),
            format!("cargo test auth{dash}"),
            format!("The budget was wrong{dash}."),
        ] {
            assert!(bundle.contains(&copied), "{copied} missing from:\n{bundle}");
        }
        assert_eq!(
            bundle.matches('\u{2014}').count(),
            5,
            "every em dash must come from the five user inputs:\n{bundle}"
        );
        assert!(!bundle.contains('\u{2013}'), "{bundle}");
    }
}
