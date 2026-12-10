// A `## MODIFIED` body replaces the whole block. The approved-base guard refuses when that
// block changed after approval. It does not notice a body that drops a SHALL sentence or an
// acceptance-criterion bullet from the block the approver was looking at (REQ-change-normative-loss-001).

/// One canonical block whose write would drop normative text.
struct NormativeLoss {
    file: String,
    target: String,
    items: Vec<String>,
}

/// Refuses a materialization that would drop SHALL sentences or acceptance-criterion bullets.
///
/// `allow_loss` is the `--allow-loss` value. It must be the effective definition approval's
/// digest, or a prefix of it at least 12 hexadecimal characters long. Anything else is a refusal
/// when there is something to lose. The changed-since-approval guard runs before this one, so a
/// moved block is reported there and this function is not asked.
fn ensure_normative_text_kept(
    root: &Path,
    record: &ChangeRecord,
    allow_loss: Option<&str>,
) -> Result<(), String> {
    let losses = collect_normative_losses(root, record)?;
    if losses.is_empty() {
        return Ok(());
    }
    let digest = definition_approval_digest(root, record)?;
    if allow_loss_matches(allow_loss, &digest) {
        return Ok(());
    }
    Err(normative_loss_refusal(record, &losses, &digest, allow_loss))
}

fn collect_normative_losses(
    root: &Path,
    record: &ChangeRecord,
) -> Result<Vec<NormativeLoss>, String> {
    if record.no_spec_change {
        return Ok(Vec::new());
    }
    let specs_dir = crate::config::load_config(root).specs_dir;
    let mut losses = Vec::new();
    for module in &record.affected_specs {
        losses.extend(module_normative_losses(root, record, &specs_dir, module)?);
    }
    Ok(losses)
}

fn module_normative_losses(
    root: &Path,
    record: &ChangeRecord,
    specs_dir: &str,
    module: &str,
) -> Result<Vec<NormativeLoss>, String> {
    let delta = read_bounded_change_text(
        root,
        &delta_path_checked(root, record, module)?,
        "semantic delta",
    )
    .map_err(|error| format!("semantic delta for {module}: {error}"))?;
    let items = parse_delta(&delta)?;
    let (spec_path, requirements_path) = canonical_module_paths(root, specs_dir, module)?;
    let spec = read_canonical_or_absent(root, &spec_path)?;
    let requirements = read_canonical_or_absent(root, &requirements_path)?;
    let mut losses = Vec::new();
    for item in items.iter().filter(|item| item.operation != DeltaOperation::Added) {
        if delta_item_is_applied(&spec, &requirements, item) {
            if applied_block_drifted(root, record, module, &spec, &requirements, item)? {
                losses.push(drifted_applied_loss(
                    root,
                    &spec_path,
                    &requirements_path,
                    item,
                ));
            }
            continue;
        }
        if let Some(loss) = item_normative_loss(root, &spec_path, &requirements_path, &spec, &requirements, item)
        {
            losses.push(loss);
        }
    }
    Ok(losses)
}

fn item_normative_loss(
    root: &Path,
    spec_path: &Path,
    requirements_path: &Path,
    spec: &str,
    requirements: &str,
    item: &DeltaItem,
) -> Option<NormativeLoss> {
    let (source, path) = match item.target {
        DeltaTarget::Requirement => (requirements, requirements_path),
        DeltaTarget::SpecSection => (spec, spec_path),
    };
    let body = block_body(source, item)?;
    let items = lost_normative_items(item, &body);
    if items.is_empty() {
        return None;
    }
    let target = match item.target {
        DeltaTarget::Requirement => item.key.clone(),
        DeltaTarget::SpecSection => format!("section `{}`", item.key),
    };
    Some(NormativeLoss {
        file: portable_project_path(root, path),
        target,
        items,
    })
}

/// The verbatim sentences and bullets `item` would drop from `body`.
///
/// Removing a requirement drops the block even when it holds neither. A removed spec section,
/// and every modified block, is a loss only for the sentences and bullets that do not survive.
fn lost_normative_items(item: &DeltaItem, body: &str) -> Vec<String> {
    let present = normative_displays(body);
    if item.operation == DeltaOperation::Removed && item.target == DeltaTarget::Requirement {
        if present.is_empty() {
            return vec![format!("### {}", item.key)];
        }
        return present;
    }
    let written = if item.operation == DeltaOperation::Removed {
        Vec::new()
    } else {
        written_units(&item.content)
    };
    present
        .into_iter()
        .filter(|display| !written.iter().any(|unit| words_in_order(unit, display)))
        .collect()
}

/// Sentences and acceptance bullets of the body about to be written, each compared on its own.
///
/// A canonical sentence must survive inside one of these units. Words gathered from two
/// sentences do not keep it.
fn written_units(content: &str) -> Vec<String> {
    let normalized = normalize_wording(content);
    let mut units = sentence_pieces(&normalized);
    units.extend(acceptance_bullet_displays(content));
    units
}

fn sentence_pieces(normalized: &str) -> Vec<String> {
    let mut pieces = Vec::new();
    let mut start = 0;
    for (index, character) in normalized.char_indices() {
        if is_sentence_boundary(normalized, index, character) {
            push_piece(&mut pieces, &normalized[start..=index]);
            start = index + character.len_utf8();
        }
    }
    push_piece(&mut pieces, &normalized[start..]);
    pieces
}

fn push_piece(pieces: &mut Vec<String>, sentence: &str) {
    let sentence = sentence.trim();
    if !sentence.is_empty() {
        pieces.push(sentence.to_string());
    }
}

fn normative_displays(body: &str) -> Vec<String> {
    let mut displays = shall_sentence_displays(&normalize_wording(body));
    displays.extend(acceptance_bullet_displays(body));
    displays
}

fn shall_sentence_displays(normalized: &str) -> Vec<String> {
    let mut displays = Vec::new();
    let mut start = 0;
    for (index, character) in normalized.char_indices() {
        if is_sentence_boundary(normalized, index, character) {
            push_shall_sentence(&mut displays, &normalized[start..=index]);
            start = index + character.len_utf8();
        }
    }
    push_shall_sentence(&mut displays, &normalized[start..]);
    displays
}

fn is_sentence_boundary(text: &str, index: usize, character: char) -> bool {
    if character != '.' && character != '!' && character != '?' {
        return false;
    }
    let after = index + character.len_utf8();
    let rest = &text[after..];
    if !rest.is_empty() && !rest.starts_with(' ') {
        return false;
    }
    if character == '.' && text[..index].chars().next_back().is_some_and(|c| c.is_ascii_digit()) {
        return false;
    }
    if character == '.' && short_word_before(text, index) {
        return false;
    }
    true
}

fn short_word_before(text: &str, index: usize) -> bool {
    let mut count = 0;
    for character in text[..index].chars().rev() {
        if !character.is_ascii_alphabetic() {
            break;
        }
        count += 1;
        if count > 2 {
            return false;
        }
    }
    count > 0
}

fn push_shall_sentence(displays: &mut Vec<String>, sentence: &str) {
    let sentence = sentence.trim();
    if sentence_has_shall(sentence) {
        displays.push(sentence.to_string());
    }
}

fn sentence_has_shall(sentence: &str) -> bool {
    sentence
        .split(|character: char| !character.is_ascii_alphanumeric() && character != '_')
        .any(|word| word == "SHALL")
}

fn acceptance_bullet_displays(body: &str) -> Vec<String> {
    let folded = body.replace("\r\n", "\n");
    let mut in_criteria = false;
    let mut bullets = Vec::new();
    for line in folded.lines() {
        let trimmed = line.trim();
        if is_acceptance_heading(trimmed) {
            in_criteria = true;
            continue;
        }
        if !in_criteria {
            continue;
        }
        if is_atx_heading(trimmed) {
            break;
        }
        if let Some(text) = bullet_text(trimmed) {
            bullets.push(text);
        } else if !trimmed.is_empty() && line.starts_with(|c: char| c == ' ' || c == '\t') {
            if let Some(last) = bullets.last_mut() {
                last.push(' ');
                last.push_str(trimmed);
            }
        }
    }
    bullets
}

fn is_acceptance_heading(trimmed: &str) -> bool {
    let text = trimmed.trim_start_matches('#').trim().trim_matches('*').trim();
    let text = text.strip_suffix(':').unwrap_or(text).trim_matches('*').trim();
    text.eq_ignore_ascii_case("acceptance criteria")
}

fn is_atx_heading(trimmed: &str) -> bool {
    let hashes = trimmed.chars().take_while(|character| *character == '#').count();
    (1..=6).contains(&hashes) && trimmed.as_bytes().get(hashes) == Some(&b' ')
}

fn bullet_text(trimmed: &str) -> Option<String> {
    let rest = ["- ", "* ", "+ "]
        .iter()
        .find_map(|marker| trimmed.strip_prefix(marker))
        .or_else(|| numbered_bullet_rest(trimmed));
    let rest = rest?.trim();
    if rest.is_empty() {
        None
    } else {
        Some(rest.to_string())
    }
}

fn numbered_bullet_rest(trimmed: &str) -> Option<&str> {
    let digits = trimmed.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    trimmed[digits..].strip_prefix(". ")
}

/// CRLF becomes LF, and runs of spaces, tabs and newlines become one space.
/// A bare carriage return stays, matching the delta digest (it is not a line ending Git rewrites).
fn normalize_wording(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut characters = text.chars().peekable();
    let mut pending_space = false;
    while let Some(character) = characters.next() {
        let linebreak = character == '\n' || (character == '\r' && characters.peek() == Some(&'\n'));
        if linebreak {
            if character == '\r' {
                characters.next();
            }
            pending_space = true;
            continue;
        }
        if character == ' ' || character == '\t' {
            pending_space = true;
            continue;
        }
        if pending_space && !out.is_empty() {
            out.push(' ');
        }
        pending_space = false;
        out.push(character);
    }
    out
}

/// Whether `needle`'s words occur in `haystack` in the same order.
///
/// An added word keeps the sentence. A deleted or replaced word does not. Comparison is on
/// ASCII word tokens, so line endings and punctuation are not wording.
fn words_in_order(haystack: &str, needle: &str) -> bool {
    let needle_words: Vec<&str> = normative_words(needle).collect();
    if needle_words.is_empty() {
        return true;
    }
    let mut index = 0;
    for word in normative_words(haystack) {
        if word == needle_words[index] {
            index += 1;
            if index == needle_words.len() {
                return true;
            }
        }
    }
    false
}

fn normative_words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|character: char| !character.is_alphanumeric() && character != '_')
        .filter(|word| !word.is_empty())
}

fn applied_block_drifted(
    root: &Path,
    record: &ChangeRecord,
    module: &str,
    spec: &str,
    requirements: &str,
    item: &DeltaItem,
) -> Result<bool, String> {
    let ledger = load_approvals(root, record)?;
    let approval = effective_definition_approval(root, record, &ledger)?;
    let Some(bases) = approval.approved_delta_bases.as_ref() else {
        return Ok(false);
    };
    let Some(base) = bases.get(&delta_base_key(module, item)) else {
        return Ok(false);
    };
    Ok(base != &canonical_block_digest(module, spec, requirements, item))
}

fn drifted_applied_loss(
    root: &Path,
    spec_path: &Path,
    requirements_path: &Path,
    item: &DeltaItem,
) -> NormativeLoss {
    let (path, target) = match item.target {
        DeltaTarget::Requirement => (requirements_path, item.key.clone()),
        DeltaTarget::SpecSection => (spec_path, format!("section `{}`", item.key)),
    };
    NormativeLoss {
        file: portable_project_path(root, path),
        target,
        items: vec![
            "the applied block no longer matches the text this change was approved against".into(),
        ],
    }
}

fn definition_approval_digest(root: &Path, record: &ChangeRecord) -> Result<String, String> {
    let ledger = load_approvals(root, record)?;
    Ok(effective_definition_approval(root, record, &ledger)?
        .digest
        .clone())
}

fn allow_loss_matches(given: Option<&str>, digest: &str) -> bool {
    let Some(given) = given.map(str::trim).filter(|value| !value.is_empty()) else {
        return false;
    };
    let given = given.to_ascii_lowercase();
    given.len() >= 12
        && given.chars().all(|character| character.is_ascii_hexdigit())
        && digest.to_ascii_lowercase().starts_with(&given)
}

fn normative_loss_refusal(
    record: &ChangeRecord,
    losses: &[NormativeLoss],
    digest: &str,
    given: Option<&str>,
) -> String {
    let short = &digest[..digest.len().min(12)];
    let mut message = format!(
        "refusing to materialize {}: the write would drop normative text:",
        record.id
    );
    for loss in losses {
        for item in &loss.items {
            message.push_str(&format!("\n- {} {}: {item}", loss.file, loss.target));
        }
    }
    if given.is_some() {
        message.push_str("\nThe digest given does not match the definition approval.");
    }
    message.push_str(&format!(
        "\nRe-run `specsync change check {} --allow-loss {short}` with the definition approval digest, or a prefix of it at least 12 hexadecimal characters.",
        record.id
    ));
    message
}
