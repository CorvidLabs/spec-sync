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
    let mut units = normative_sentences(content);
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
    let mut displays = normative_sentences(body);
    displays.retain(|sentence| sentence_has_shall(sentence));
    displays.extend(acceptance_bullet_displays(body));
    displays
}

/// The sentences of `text`, each list item apart from the text around it.
///
/// Collapsing newlines alone would join `- The system` and `- SHALL log every actor.` into one
/// sentence, and that sentence would hide a dropped SHALL. An item under an open SHALL sentence
/// carries that sentence, so `The tool SHALL refuse when:` with two items is two obligations.
fn normative_sentences(text: &str) -> Vec<String> {
    let folded = text.replace("\r\n", "\n");
    let mut walk = SentenceWalk::default();
    let mut after_blank = false;
    for line in folded.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            after_blank = true;
            continue;
        }
        if is_atx_heading(trimmed) || is_acceptance_heading(trimmed) {
            walk.close_block();
            walk.lead_ins.clear();
        } else if let Some(item) = bullet_text(trimmed) {
            walk.start_item(indent_width(line), &item);
        } else {
            // Text at the margin after a blank line is a new paragraph. Anything else continues
            // the paragraph or the item above it.
            if after_blank && walk.item_indent.is_some() && !line.starts_with([' ', '\t']) {
                walk.close_block();
                walk.lead_ins.clear();
            }
            walk.block.push('\n');
            walk.block.push_str(line);
        }
        after_blank = false;
    }
    walk.close_block();
    walk.sentences
}

/// The state of one [`normative_sentences`] pass.
#[derive(Default)]
struct SentenceWalk {
    sentences: Vec<String>,
    /// The paragraph or list item being read.
    block: String,
    /// The indentation of the item being read, or `None` for a paragraph.
    item_indent: Option<usize>,
    /// Open SHALL sentences that a list below them continues, outermost first, each with the
    /// indentation of the item it came from. A paragraph's has none.
    lead_ins: Vec<(Option<usize>, String)>,
}

impl SentenceWalk {
    fn start_item(&mut self, indent: usize, text: &str) {
        self.close_block();
        // An item is under a lead-in only when it is indented further than the lead-in's item.
        self.lead_ins
            .retain(|(owner, _)| owner.is_none_or(|owner| owner < indent));
        self.item_indent = Some(indent);
        self.block.push_str(text);
    }

    fn close_block(&mut self) {
        let block = std::mem::take(&mut self.block);
        let owner = self.item_indent.take();
        let mut pieces = sentence_pieces(&normalize_wording(&block));
        if owner.is_some()
            && let Some((_, lead_in)) = self.lead_ins.last()
        {
            for piece in &mut pieces {
                // An item with its own SHALL is its own sentence. Joined to the lead-in, words
                // from both could keep a `SHALL NOT` that neither one states.
                if !sentence_has_shall(piece) {
                    *piece = format!("{lead_in} {piece}");
                }
            }
        }
        if owner.is_none() && !pieces.is_empty() {
            self.lead_ins.clear();
        }
        if let Some(last) = pieces.last()
            && sentence_has_shall(last)
            && !ends_sentence(last)
        {
            self.lead_ins.push((owner, last.clone()));
        }
        self.sentences.extend(pieces);
    }
}

fn ends_sentence(sentence: &str) -> bool {
    sentence
        .trim_end_matches(is_closing_quote)
        .ends_with(['.', '!', '?'])
}

/// Columns of leading whitespace, with a tab reaching the next multiple of four.
fn indent_width(line: &str) -> usize {
    let mut width = 0;
    for character in line.chars() {
        match character {
            ' ' => width += 1,
            '\t' => width += 4 - width % 4,
            _ => break,
        }
    }
    width
}

fn is_sentence_boundary(text: &str, index: usize, character: char) -> bool {
    if character != '.' && character != '!' && character != '?' {
        return false;
    }
    let after = index + character.len_utf8();
    // `2.0` has no space, so it stays one sentence. A closing quote may sit
    // between the mark and the space, as in `record.” A note`.
    let rest = text[after..].trim_start_matches(is_closing_quote);
    rest.is_empty() || rest.starts_with(char::is_whitespace)
}

fn is_closing_quote(character: char) -> bool {
    matches!(
        character,
        '"' | '\'' | '`' | '\u{2019}' | '\u{201D}' | '\u{00BB}'
    )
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
        } else if !trimmed.is_empty()
            && line.starts_with([' ', '\t'])
            && let Some(last) = bullets.last_mut()
        {
            last.push(' ');
            last.push_str(trimmed);
        }
    }
    bullets
}

fn is_acceptance_heading(trimmed: &str) -> bool {
    let text = trimmed.trim_start_matches('#').trim();
    let text = text.trim_end_matches('#').trim();
    let text = text.trim_matches('*').trim();
    let text = text.strip_suffix(':').unwrap_or(text).trim();
    let text = text.trim_matches('*').trim();
    text.eq_ignore_ascii_case("acceptance criteria")
}

fn is_atx_heading(trimmed: &str) -> bool {
    let hashes = trimmed.chars().take_while(|character| *character == '#').count();
    (1..=6).contains(&hashes) && trimmed.as_bytes().get(hashes) == Some(&b' ')
}

fn bullet_text(trimmed: &str) -> Option<String> {
    let rest = unordered_bullet_rest(trimmed).or_else(|| numbered_bullet_rest(trimmed));
    let rest = rest?.trim();
    if rest.is_empty() {
        None
    } else {
        Some(rest.to_string())
    }
}

fn unordered_bullet_rest(trimmed: &str) -> Option<&str> {
    let rest = trimmed
        .strip_prefix('-')
        .or_else(|| trimmed.strip_prefix('*'))
        .or_else(|| trimmed.strip_prefix('+'))?;
    if rest.starts_with([' ', '\t']) {
        Some(rest)
    } else {
        None
    }
}

fn numbered_bullet_rest(trimmed: &str) -> Option<&str> {
    let digits = trimmed.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    let rest = &trimmed[digits..];
    let rest = rest.strip_prefix('.').or_else(|| rest.strip_prefix(')'))?;
    if rest.starts_with([' ', '\t']) {
        Some(rest)
    } else {
        None
    }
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
