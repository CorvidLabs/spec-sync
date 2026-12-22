use crate::types::Frontmatter;
use crate::util::levenshtein;
use regex::Regex;
use serde::Deserialize;
use serde::de::{IgnoredAny, MapAccess, SeqAccess, Visitor};
use std::borrow::Cow;
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::fmt;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};

/// Parsed spec file: frontmatter + markdown body.
#[derive(Clone)]
pub struct ParsedSpec {
    pub frontmatter: Frontmatter,
    pub body: String,
    /// Hard frontmatter problems (duplicate keys, wrong shapes, unclosed
    /// brackets/quotes). The offending text is included in each message.
    pub errors: Vec<String>,
    /// Soft frontmatter problems (non-numeric versions, ignored garbage lines).
    pub warnings: Vec<String>,
}

/// `[ \t\r]*` after each delimiter is the SAME rule [`is_frontmatter_delimiter`] applies, spelled
/// in regex because this parser is regex-driven. The two must not drift: a delimiter shape one
/// reader accepts and another does not is how a document comes to mean two things at once
/// (#716), and `all_frontmatter_readers_agree_on_what_a_delimiter_is` fails if they ever do.
static FRONTMATTER_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)^---[ \t\r]*\n(.*?)\n---[ \t\r]*\n(.*)$").unwrap());

/// The next `## ` heading that is not a deeper heading.
static H2_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^## [^#]").unwrap());
/// A `### ` sub-heading at a line start.
static H3_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)(?:^|\n)(### )").unwrap());
/// Every `## ` heading with its title captured.
static ANY_H2_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^## (.+?)\s*$").unwrap());

/// The `## <section>` heading pattern for one section name, compiled once per distinct name.
/// Section names repeat across every spec, so the per-call compile this replaces ran hundreds
/// of times per check for patterns that are always the same.
fn section_heading_re(section: &str) -> std::sync::Arc<Regex> {
    // Readers dominate (every section check of every spec), and a parallel check
    // validates many specs at once: an exclusive lock here became a convoy, so
    // lookups take a shared read and only a miss takes the write.
    static CACHE: LazyLock<
        std::sync::RwLock<std::collections::HashMap<String, std::sync::Arc<Regex>>>,
    > = LazyLock::new(|| std::sync::RwLock::new(std::collections::HashMap::new()));
    if let Some(re) = CACHE
        .read()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .get(section)
    {
        return std::sync::Arc::clone(re);
    }
    let mut cache = CACHE
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(re) = cache.get(section) {
        return std::sync::Arc::clone(re);
    }
    let escaped = regex::escape(section);
    let re = std::sync::Arc::new(Regex::new(&format!(r"(?m)^## {escaped}\s*$")).unwrap());
    cache.insert(section.to_string(), std::sync::Arc::clone(&re));
    re
}

const INVALID_YAML_FRONTMATTER_ERROR: &str = "invalid YAML frontmatter";
const DUPLICATE_YAML_KEY_ERROR: &str = "duplicate YAML frontmatter key";
const DUPLICATE_IMPLEMENTS_ERROR: &str = "duplicate `implements` issue-reference field";
const DUPLICATE_TRACKS_ERROR: &str = "duplicate `tracks` issue-reference field";
const INVALID_IMPLEMENTS_SHAPE_ERROR: &str =
    "`implements` must be a list of unsigned issue numbers";
const INVALID_TRACKS_SHAPE_ERROR: &str = "`tracks` must be a list of unsigned issue numbers";
const INVALID_IMPLEMENTS_NUMBER_ERROR: &str =
    "`implements` contains an invalid unsigned issue number";
const INVALID_TRACKS_NUMBER_ERROR: &str = "`tracks` contains an invalid unsigned issue number";

#[derive(Default)]
struct CheckedIssueReferences {
    implements: Vec<u64>,
    tracks: Vec<u64>,
}

struct ImplementsIssueNumbers(Vec<u64>);
struct TracksIssueNumbers(Vec<u64>);

impl<'de> Deserialize<'de> for CheckedIssueReferences {
    fn deserialize<Deserializer>(deserializer: Deserializer) -> Result<Self, Deserializer::Error>
    where
        Deserializer: serde::Deserializer<'de>,
    {
        deserializer.deserialize_map(CheckedIssueReferencesVisitor)
    }
}

struct CheckedIssueReferencesVisitor;

impl<'de> Visitor<'de> for CheckedIssueReferencesVisitor {
    type Value = CheckedIssueReferences;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("YAML frontmatter mapping")
    }

    fn visit_map<Mapping>(self, mut mapping: Mapping) -> Result<Self::Value, Mapping::Error>
    where
        Mapping: MapAccess<'de>,
    {
        let mut references = CheckedIssueReferences::default();
        let mut implements_seen = false;
        let mut tracks_seen = false;

        while let Some(key) = mapping.next_key::<String>()? {
            match key.as_str() {
                "implements" => {
                    if implements_seen {
                        return Err(serde::de::Error::custom(DUPLICATE_IMPLEMENTS_ERROR));
                    }
                    implements_seen = true;
                    references.implements = mapping.next_value::<ImplementsIssueNumbers>()?.0;
                }
                "tracks" => {
                    if tracks_seen {
                        return Err(serde::de::Error::custom(DUPLICATE_TRACKS_ERROR));
                    }
                    tracks_seen = true;
                    references.tracks = mapping.next_value::<TracksIssueNumbers>()?.0;
                }
                _ => {
                    mapping.next_value::<IgnoredAny>()?;
                }
            }
        }

        Ok(references)
    }
}

impl<'de> Deserialize<'de> for ImplementsIssueNumbers {
    fn deserialize<Deserializer>(deserializer: Deserializer) -> Result<Self, Deserializer::Error>
    where
        Deserializer: serde::Deserializer<'de>,
    {
        deserialize_issue_number_list(
            deserializer,
            INVALID_IMPLEMENTS_SHAPE_ERROR,
            INVALID_IMPLEMENTS_NUMBER_ERROR,
        )
        .map(Self)
    }
}

impl<'de> Deserialize<'de> for TracksIssueNumbers {
    fn deserialize<Deserializer>(deserializer: Deserializer) -> Result<Self, Deserializer::Error>
    where
        Deserializer: serde::Deserializer<'de>,
    {
        deserialize_issue_number_list(
            deserializer,
            INVALID_TRACKS_SHAPE_ERROR,
            INVALID_TRACKS_NUMBER_ERROR,
        )
        .map(Self)
    }
}

fn deserialize_issue_number_list<'de, Deserializer>(
    deserializer: Deserializer,
    shape_error: &'static str,
    number_error: &'static str,
) -> Result<Vec<u64>, Deserializer::Error>
where
    Deserializer: serde::Deserializer<'de>,
{
    deserializer.deserialize_any(IssueNumberListVisitor {
        shape_error,
        number_error,
    })
}

struct IssueNumberListVisitor {
    shape_error: &'static str,
    number_error: &'static str,
}

impl<'de> Visitor<'de> for IssueNumberListVisitor {
    type Value = Vec<u64>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("list of positive unsigned issue numbers")
    }

    fn visit_bool<Error>(self, _value: bool) -> Result<Self::Value, Error>
    where
        Error: serde::de::Error,
    {
        Err(Error::custom(self.shape_error))
    }

    fn visit_i64<Error>(self, _value: i64) -> Result<Self::Value, Error>
    where
        Error: serde::de::Error,
    {
        Err(Error::custom(self.shape_error))
    }

    fn visit_u64<Error>(self, _value: u64) -> Result<Self::Value, Error>
    where
        Error: serde::de::Error,
    {
        Err(Error::custom(self.shape_error))
    }

    fn visit_f64<Error>(self, _value: f64) -> Result<Self::Value, Error>
    where
        Error: serde::de::Error,
    {
        Err(Error::custom(self.shape_error))
    }

    fn visit_str<Error>(self, _value: &str) -> Result<Self::Value, Error>
    where
        Error: serde::de::Error,
    {
        Err(Error::custom(self.shape_error))
    }

    fn visit_string<Error>(self, _value: String) -> Result<Self::Value, Error>
    where
        Error: serde::de::Error,
    {
        Err(Error::custom(self.shape_error))
    }

    fn visit_none<Error>(self) -> Result<Self::Value, Error>
    where
        Error: serde::de::Error,
    {
        Err(Error::custom(self.shape_error))
    }

    fn visit_unit<Error>(self) -> Result<Self::Value, Error>
    where
        Error: serde::de::Error,
    {
        Err(Error::custom(self.shape_error))
    }

    fn visit_map<Mapping>(self, _mapping: Mapping) -> Result<Self::Value, Mapping::Error>
    where
        Mapping: MapAccess<'de>,
    {
        Err(serde::de::Error::custom(self.shape_error))
    }

    fn visit_seq<Sequence>(self, mut sequence: Sequence) -> Result<Self::Value, Sequence::Error>
    where
        Sequence: SeqAccess<'de>,
    {
        let mut numbers = Vec::new();
        while let Some(number) = sequence
            .next_element::<u64>()
            .map_err(|_| serde::de::Error::custom(self.number_error))?
        {
            if number == 0 {
                return Err(serde::de::Error::custom(self.number_error));
            }
            numbers.push(number);
        }
        Ok(numbers)
    }
}

/// Parse and validate top-level GitHub issue references from YAML frontmatter.
///
/// Unknown extension fields remain valid YAML but are otherwise ignored. Errors are
/// intentionally stable and content-free so callers can safely expose them.
pub fn parse_checked_issue_references(content: &str) -> Result<(Vec<u64>, Vec<u64>), String> {
    let content = content.trim_start_matches('\u{feff}');
    // Reads the block through the one delimiter scan (#716). The hand-rolled pair of
    // `strip_prefix`/`split_once` chains this replaces required BOTH delimiters to carry the SAME
    // line ending, so a document opened with LF and closed with CRLF was reported as having no
    // frontmatter at all; and a closer padded with a trailing space was walked past, feeding body
    // prose to the YAML parser and reporting the references as invalid when they were not.
    //
    // An EMPTY block is refused exactly as it was before: `split_once` could not produce one, so
    // `---` immediately followed by `---` has always been "missing or malformed" here. That is
    // not an accident worth inheriting silently, so it is asserted rather than assumed.
    let Some(frontmatter) = split_frontmatter(content)
        .map(|(frontmatter, _)| frontmatter)
        .filter(|frontmatter| !frontmatter.is_empty())
    else {
        return Err("missing or malformed YAML frontmatter".to_string());
    };

    let options = serde_saphyr::options! {
        duplicate_keys: serde_saphyr::DuplicateKeyPolicy::Error,
        with_snippet: false,
    };
    // The scan returns the block with its final line ending; the previous split did not. Trim so
    // the YAML handed to the deserializer is byte-identical to what it received before.
    let frontmatter = format!("{}\n", frontmatter.trim_end_matches(['\r', '\n']));
    let references =
        serde_saphyr::from_str_with_options::<CheckedIssueReferences>(&frontmatter, options)
            .map_err(checked_issue_reference_error)?;

    Ok((references.implements, references.tracks))
}

fn checked_issue_reference_error(error: serde_saphyr::Error) -> String {
    match error.without_snippet() {
        serde_saphyr::Error::Message { msg, .. }
            if [
                DUPLICATE_IMPLEMENTS_ERROR,
                DUPLICATE_TRACKS_ERROR,
                INVALID_IMPLEMENTS_SHAPE_ERROR,
                INVALID_TRACKS_SHAPE_ERROR,
                INVALID_IMPLEMENTS_NUMBER_ERROR,
                INVALID_TRACKS_NUMBER_ERROR,
            ]
            .contains(&msg.as_str()) =>
        {
            msg.clone()
        }
        serde_saphyr::Error::DuplicateMappingKey { key, .. } => match key.as_deref() {
            Some("implements") => DUPLICATE_IMPLEMENTS_ERROR.to_string(),
            Some("tracks") => DUPLICATE_TRACKS_ERROR.to_string(),
            _ => DUPLICATE_YAML_KEY_ERROR.to_string(),
        },
        _ => INVALID_YAML_FRONTMATTER_ERROR.to_string(),
    }
}

/// One entry of the frontmatter parse memo: the parsed result, and the document
/// bytes it occupies in the memo's byte budget.
struct MemoEntry {
    bytes: usize,
    parsed: Option<Arc<ParsedSpec>>,
}

/// A content-keyed memo of parsed frontmatter, bounded by a summed byte budget.
///
/// The sum of the documents it holds never exceeds `budget`: on insert, the
/// oldest entries are evicted first until the new document fits, and a single
/// document whose own bytes exceed the budget is never memoised. The map stays
/// keyed by full document bytes, and malformed results (no frontmatter) are
/// memoised too.
struct FrontmatterMemo {
    budget: usize,
    /// Insertion order, oldest first, for oldest-first eviction.
    order: VecDeque<String>,
    entries: HashMap<String, MemoEntry>,
    /// Sum of the document bytes currently held.
    total_bytes: usize,
}

impl FrontmatterMemo {
    fn new(budget: usize) -> Self {
        Self {
            budget,
            order: VecDeque::new(),
            entries: HashMap::new(),
            total_bytes: 0,
        }
    }

    /// The memoised parse for `content`, if the content is held: `Some(None)` for
    /// a memoised malformed result, `Some(Some(parsed))` for a valid one, `None`
    /// on a miss.
    fn get(&self, content: &str) -> Option<Option<Arc<ParsedSpec>>> {
        self.entries
            .get(content)
            .map(|entry| entry.parsed.as_ref().cloned())
    }

    /// Record the parse for `content`, evicting oldest entries first until it
    /// fits the budget. A document above the budget is never recorded.
    ///
    /// A duplicate insert (two threads can both miss the memo and both insert
    /// the same content) removes the previous entry and its order position
    /// first, so bytes are never double-counted and no stale slot accumulates.
    fn insert(&mut self, content: &str, parsed: Option<ParsedSpec>) {
        let bytes = content.len();
        if bytes > self.budget {
            return;
        }
        if let Some(old) = self.entries.remove(content) {
            self.total_bytes -= old.bytes;
            // O(n) over the budget-bounded entry count, keeping the one-slot-per-entry
            // invariant exact.
            self.order.retain(|key| key != content);
        }
        while self.total_bytes + bytes > self.budget {
            match self.order.pop_front() {
                Some(old) => {
                    if let Some(entry) = self.entries.remove(&old) {
                        self.total_bytes -= entry.bytes;
                    }
                }
                None => break,
            }
        }
        self.order.push_back(content.to_string());
        self.entries.insert(
            content.to_string(),
            MemoEntry {
                bytes,
                parsed: parsed.map(Arc::new),
            },
        );
        self.total_bytes += bytes;
    }
}

/// The byte budget of the frontmatter parse memo: the sum of the documents it holds
/// never exceeds this. A few MB covers the whole CLI spec workload (a few MB total),
/// so its memo hits are unchanged, while a long-lived process (e.g. the MCP server)
/// cannot grow the memo toward GBs.
const PARSE_MEMO_BUDGET: usize = 4 * 1024 * 1024; // 4 MiB

/// Parse YAML frontmatter from a spec file.
/// Zero-dependency YAML: uses regex, no YAML parser needed.
///
/// CRLF input is accepted. `FRONTMATTER_RE` is LF-only, and there is no
/// "normalize before you call me" convention to lean on — measured, 21 of the 39
/// call sites outside this module normalize and 18 do not, so a Windows checkout
/// made `specsync view` fail with "Cannot parse frontmatter" on every spec (#696).
/// Normalizing here fixes every one of those callers without touching any of them,
/// where an obligation on 18 call sites would be unenforceable and fail silently.
/// The returned `body` is always LF-only, which is what every caller already
/// assumed it was — including a document whose frontmatter is LF and whose body
/// is CRLF, which returned CRLF before normalization landed here and returns LF
/// now. That was an undisclosed consequence of #696; every consumer is read-only
/// analysis that never maps back to raw file bytes, and it is pinned by test and
/// stated in the spec rather than left to be rediscovered (#716).
///
/// Delimiters follow [`is_frontmatter_delimiter`]: three dashes and trailing
/// whitespace, at both ends. A closer padded with a trailing space used to be
/// walked past, so the frontmatter capture ran on to the first horizontal rule in
/// the body — feeding prose to the YAML line parser and returning a body cut at
/// that rule (#716).
pub fn parse_frontmatter(content: &str) -> Option<ParsedSpec> {
    // A content-keyed memo: parsing is a pure function of the document, and one run parses the
    // same specs several times (validation, coverage's specced-file collection, ownership
    // pre-passes). The memo is bounded by a summed byte budget over the documents it holds —
    // on insert, the oldest entry is evicted first until the new document fits, and a document
    // above the budget is never memoised — so a long-lived process cannot grow it without limit
    // however large the individual documents are. Malformed results (no frontmatter) are
    // memoised too.
    static PARSE_MEMO: OnceLock<Mutex<FrontmatterMemo>> = OnceLock::new();
    let memo = PARSE_MEMO.get_or_init(|| Mutex::new(FrontmatterMemo::new(PARSE_MEMO_BUDGET)));
    {
        let guard = memo.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(memoised) = guard.get(content) {
            // A memoised result: a valid parse, or a memoised malformed one (None).
            let parsed = memoised?;
            return Some(parsed.as_ref().clone());
        }
    }
    let parsed = parse_frontmatter_uncached(content);
    {
        let mut guard = memo.lock().unwrap_or_else(|p| p.into_inner());
        guard.insert(content, parsed.clone());
    }
    parsed
}

fn parse_frontmatter_uncached(content: &str) -> Option<ParsedSpec> {
    // A leading UTF-8 BOM (U+FEFF) is a non-semantic encoding marker that some
    // editors prepend; left in place it sits before the opening `---`, so the
    // `^---` anchor fails and a perfectly valid spec is reported as having
    // "malformed frontmatter" (the delimiters are right there — the user just
    // can't see the invisible byte). Strip leading BOM(s) only (a U+FEFF anywhere
    // else is real content and is left untouched); this is lossless.
    let content = content.trim_start_matches('\u{feff}');
    // Guarded so an LF document — every tracked spec in this repository — allocates
    // nothing and takes the borrowed path.
    let normalized: Cow<'_, str> = if content.contains('\r') {
        Cow::Owned(content.replace("\r\n", "\n"))
    } else {
        Cow::Borrowed(content)
    };
    let content: &str = normalized.as_ref();
    let caps = FRONTMATTER_RE.captures(content)?;
    let yaml_block = caps.get(1)?.as_str();
    let body = caps.get(2)?.as_str().to_string();

    let mut fm = Frontmatter::default();
    let mut errors: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    let mut current_key: Option<String> = None;
    let mut current_list: Vec<String> = Vec::new();
    let mut seen_keys: HashSet<String> = HashSet::new();

    for line in yaml_block.lines() {
        // List item: "  - value" (supports spaces or tabs for indentation)
        if let Some(stripped) = line.trim_start().strip_prefix("- ")
            && current_key.is_some()
        {
            match unquote_yaml_scalar(&strip_yaml_comment(stripped.trim())) {
                Ok(item) => current_list.push(item),
                Err(error) => errors.push(error),
            }
            continue;
        }

        // Key-value: "key: value" or "key:"
        if let Some(colon_pos) = line.find(':') {
            let key = line[..colon_pos].trim();
            if key.is_empty() || key.contains(' ') {
                continue;
            }

            // Flush previous list
            if let Some(prev_key) = current_key.take() {
                set_field(&mut fm, &prev_key, &current_list);
                current_list.clear();
            }

            // Duplicate keys are a validation bypass (a hidden second
            // `status: draft` silently disables all section/export checks).
            // Reject loudly with the offending line.
            if !seen_keys.insert(key.to_string()) {
                errors.push(format!(
                    "Frontmatter duplicate key `{key}` (offending line: `{}`) — remove the duplicate; the last value would silently win",
                    line.trim()
                ));
            }

            let raw_value = strip_yaml_comment(line[colon_pos + 1..].trim());
            // A flow-style list keeps its brackets for `parse_flow_string_list`,
            // which unquotes its own items.
            let value = if raw_value.starts_with('[') {
                raw_value
            } else {
                match unquote_yaml_scalar(&raw_value) {
                    Ok(unquoted) => unquoted,
                    Err(error) => {
                        errors.push(error);
                        continue;
                    }
                }
            };

            if value.is_empty() || value == "[]" {
                current_key = Some(key.to_string());
                current_list.clear();
            } else {
                set_scalar(
                    &mut fm,
                    key,
                    &value,
                    line.trim(),
                    &mut errors,
                    &mut warnings,
                );
            }
            continue;
        }

        // Blank or comment line: flush
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            if let Some(prev_key) = current_key.take() {
                set_field(&mut fm, &prev_key, &current_list);
                current_list.clear();
            }
        } else {
            // A non-empty, non-comment line that is neither `key: value` nor a
            // list item under an active key cannot be parsed — surface it
            // instead of silently dropping it.
            warnings.push(format!(
                "Ignoring malformed frontmatter line (expected `key: value`): `{trimmed}`"
            ));
        }
    }

    // Flush trailing list
    if let Some(prev_key) = current_key.take() {
        set_field(&mut fm, &prev_key, &current_list);
    }

    Some(ParsedSpec {
        frontmatter: fm,
        body,
        errors,
        warnings,
    })
}

/// The body of a Markdown document, with YAML frontmatter removed, borrowed from the input.
///
/// The single canonical stripper (#696). Frontmatter stripping had four implementations in this
/// repository and they disagreed; two deleted body content rather than merely leaving frontmatter
/// behind, and neither failure raised an error. A delimiter line is three dashes and nothing but
/// whitespace after them, at both ends of the block — see [`is_frontmatter_delimiter`] for what
/// that admits, what it refuses, and why the line stops where it does (#716). A document that
/// opens with anything else is returned whole, which for a caller counting prose means the YAML
/// reads as content; that residual is stated in `parser.spec.md` rather than guessed at.
///
/// Use this one — it is correct on all six axes that
/// separated them: LF, CRLF, a leading BOM, unterminated frontmatter, a closing delimiter at EOF,
/// and a horizontal rule in the body. Any one of those alone is survivable, which is why a partial
/// implementation looks correct until it meets the combination.
///
/// Unlike [`parse_frontmatter`] this does not normalize: the return borrows, so a CRLF body comes
/// back with its CRLFs intact. Callers that need LF should normalize their own input or go
/// through [`parse_frontmatter`].
///
/// Frontmatter ends at its CLOSING delimiter LINE, never at the next `---` anywhere in the
/// document. Splitting on the delimiter and taking the third field looks equivalent and is not:
/// a body with a horizontal rule loses everything after it, and lost prose reads exactly like
/// prose nobody ever wrote.
pub fn strip_frontmatter(text: &str) -> &str {
    // A leading UTF-8 BOM must not hide the opening delimiter.
    let text = text.trim_start_matches('\u{feff}');
    match split_frontmatter(text) {
        Some((_, body)) => body,
        // No opening delimiter, or frontmatter that never closes: keep the whole document rather
        // than guess where the block ended.
        None => text,
    }
}

/// True when `line` — one line including its terminator, if it has one — is a frontmatter
/// delimiter.
///
/// EXACTLY three dashes, then nothing but horizontal whitespace and the line ending. Both ends
/// of the block are held to this same rule, in either line encoding.
///
/// Trailing whitespace is tolerated (#716). An author cannot see a trailing space, every Markdown
/// frontmatter implementation ignores one, and refusing it was not a safety property but a
/// silent one: a `---  ` OPENER left the YAML in the body, where `change`'s completeness gate
/// counted it as prose and approved an artifact with nothing written in it; a `---  ` CLOSER made
/// the scan walk past the real end of the block and stop at the first horizontal rule in the
/// body, deleting the prose above it.
///
/// The tolerance stops exactly there, and that is the load-bearing half. `----` is a legal
/// Markdown thematic break, and a document that opens with one is a document, not frontmatter:
/// accepting it would make this scan run forward to the next rule and return a body cut at it —
/// and prose lost that way reads exactly like prose nobody ever wrote (#697, #699, #705). Leading
/// whitespace is refused for the same reason. Anything else that begins with three dashes —
/// `----`, `--- x`, `---change: x` — is content, and the document is returned whole.
fn is_frontmatter_delimiter(line: &str) -> bool {
    line.trim_end_matches([' ', '\t', '\r', '\n']) == "---"
}

/// The YAML frontmatter block and the Markdown body of `text`, or `None` when `text` does not
/// open with a delimiter line or never closes one.
///
/// The one delimiter scan in this repository. Frontmatter stripping had four implementations that
/// disagreed (#696); this keeps the reader that survived and the issue-reference reader from
/// becoming the next pair, because a delimiter rule written twice is a delimiter rule that will
/// eventually be loosened once.
///
/// The caller strips any leading BOM: byte offsets here are into `text` as given.
fn split_frontmatter(text: &str) -> Option<(&str, &str)> {
    let mut lines = text.split_inclusive('\n');
    // The opener must be a delimiter line AND be terminated by a newline. A document that is
    // nothing but `---` opens no block, and there is no body to return.
    let open = lines.next().filter(|line| line.ends_with('\n'))?;
    if !is_frontmatter_delimiter(open) {
        return None;
    }
    // BOTH line endings, and they need not match each other: a Windows-authored companion
    // otherwise keeps its frontmatter and every untouched scaffold reports itself as recorded
    // knowledge.
    let after_open = &text[open.len()..];
    let mut offset = 0usize;
    for line in after_open.split_inclusive('\n') {
        if is_frontmatter_delimiter(line) {
            return Some((&after_open[..offset], &after_open[offset + line.len()..]));
        }
        offset += line.len();
    }
    None
}

/// Remove matched surrounding YAML quotes from a scalar, and any comment that
/// follows the closing quote.
///
/// Quoting is valid YAML and is the documented answer for a path containing a
/// space or a leading special character, but block scalars and block list items
/// used to keep their quotes: `- "src/a.rs"` was resolved as the literal path
/// `"src/a.rs"`, reported as a missing source file, and then cascaded into a
/// bogus "documents X but no matching export found" — while frontmatter was
/// still reported valid, so nothing pointed at the quotes. Flow-style lists
/// (`files: ["a", "b"]`) already unquoted via [`parse_flow_string_list`]; this
/// closes the asymmetry.
///
/// An opening quote with no match is an error rather than a silently retained
/// literal, matching the flow-style list behavior.
fn unquote_yaml_scalar(value: &str) -> Result<String, String> {
    let unterminated = || format!("Frontmatter has an unterminated quoted string: `{value}`");
    for quote in ['"', '\''] {
        let Some(rest) = value.strip_prefix(quote) else {
            continue;
        };
        let close = rest.find(quote).ok_or_else(unterminated)?;
        // Anything after the closing quote may only be a comment.
        let trailing = rest[close + quote.len_utf8()..].trim();
        if !trailing.is_empty() && !trailing.starts_with('#') {
            return Err(unterminated());
        }
        return Ok(rest[..close].to_string());
    }
    Ok(value.to_string())
}

/// Strip inline YAML comments from a value.
/// Handles: `value # comment` → `value`
/// Preserves: `value` (no comment), quoted strings with `#` inside.
fn strip_yaml_comment(value: &str) -> String {
    // Don't strip from quoted strings or bracket arrays
    if value.starts_with('"') || value.starts_with('\'') || value.starts_with('[') {
        return value.to_string();
    }
    // Find ` # ` pattern (space-hash-space) which is a YAML comment
    if let Some(pos) = value.find(" #") {
        // Verify the # is followed by a space or is at end of string (YAML comment convention)
        let after = &value[pos + 2..];
        if after.is_empty() || after.starts_with(' ') {
            return value[..pos].trim_end().to_string();
        }
    }
    value.to_string()
}

/// Fields that must hold a YAML list of strings.
const LIST_FIELDS: &[&str] = &["files", "db_tables", "depends_on"];

fn set_scalar(
    fm: &mut Frontmatter,
    key: &str,
    value: &str,
    offending_line: &str,
    errors: &mut Vec<String>,
    warnings: &mut Vec<String>,
) {
    // List fields given a non-list shape: a mapping (`depends_on: {a: b}`)
    // would otherwise parse to an empty list and silently validate nothing.
    if LIST_FIELDS.contains(&key) {
        if value.starts_with('{') {
            errors.push(format!(
                "Frontmatter field `{key}` must be a YAML list, got a mapping (offending line: `{offending_line}`)"
            ));
            return;
        }
        if value.starts_with('[') {
            // Flow-style list (`depends_on: [a, b]`) — the form `specsync new`
            // scaffolds. Parse it; an unclosed bracket is a hard error.
            match parse_flow_string_list(value) {
                Ok(items) => set_field(fm, key, &items),
                Err(message) => errors.push(message),
            }
            return;
        }
        // A bare scalar (`depends_on: auth`) is treated as a one-item list,
        // matching YAML's leniency, but flagged so typos are visible.
        warnings.push(format!(
            "Frontmatter field `{key}` should be a YAML list, got scalar `{value}` — treating it as a one-item list"
        ));
        set_field(fm, key, std::slice::from_ref(&value.to_string()));
        return;
    }
    match key {
        "module" => fm.module = Some(value.to_string()),
        "version" => {
            if !is_version_shaped(value) {
                warnings.push(format!(
                    "Frontmatter `version` should be a plain number, got `{value}`"
                ));
            }
            fm.version = Some(value.to_string());
        }
        "status" => fm.status = Some(value.to_string()),
        "agent_policy" => fm.agent_policy = Some(value.to_string()),
        // Handle inline bracket arrays like `implements: [42, 57]`
        "implements" => fm.implements = parse_inline_issue_numbers(value),
        "tracks" => fm.tracks = parse_inline_issue_numbers(value),
        // A scalar `depends_on: alpha` (or inline `depends_on: [a, b]`) used to
        // be silently DROPPED — the dependency edge vanished from validation
        // and graphing with no diagnostic. Normalize it into the list so the
        // edge is enforced, and warn so the typo is visible.
        "depends_on" => {
            fm.depends_on = parse_inline_string_list(value);
            if !value.trim_start().starts_with('[') {
                eprintln!(
                    "warning: scalar `depends_on: {value}` should be a YAML list (`depends_on: [{value}]`); treating it as a single dependency"
                );
            }
        }
        _ => {}
    }
}

fn is_version_shaped(value: &str) -> bool {
    let unquoted = value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
        .unwrap_or(value);
    !unquoted.is_empty()
        && unquoted
            .split('.')
            .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()))
}

/// Parse a flow-style YAML string list: `[a, b, "c"]` → `vec![a, b, c]`.
/// Rejects unclosed brackets and unterminated quotes loudly.
fn parse_flow_string_list(value: &str) -> Result<Vec<String>, String> {
    let inner = value
        .strip_prefix('[')
        .and_then(|v| v.strip_suffix(']'))
        .ok_or_else(|| {
            format!("Frontmatter flow-style list is missing a closing `]`: `{value}`")
        })?;
    let mut items = Vec::new();
    for raw in inner.split(',') {
        let item = raw.trim();
        if item.is_empty() {
            continue;
        }
        let unquoted = if let Some(rest) = item.strip_prefix('"') {
            rest.strip_suffix('"').ok_or_else(|| {
                format!("Frontmatter list has an unterminated quoted string: `{item}`")
            })?
        } else if let Some(rest) = item.strip_prefix('\'') {
            rest.strip_suffix('\'').ok_or_else(|| {
                format!("Frontmatter list has an unterminated quoted string: `{item}`")
            })?
        } else {
            item
        };
        items.push(unquoted.to_string());
    }
    Ok(items)
}

fn parse_inline_string_list(value: &str) -> Vec<String> {
    let s = value.trim();
    let inner = if s.starts_with('[') && s.ends_with(']') {
        &s[1..s.len() - 1]
    } else {
        s
    };
    inner
        .split(',')
        .map(|v| v.trim().trim_matches('"').trim_matches('\'').to_string())
        .filter(|v| !v.is_empty())
        .collect()
}

/// Parse an inline bracket array of issue numbers: `[42, 57]` → vec![42, 57].
fn parse_inline_issue_numbers(value: &str) -> Vec<u64> {
    let s = value.trim();
    let inner = if s.starts_with('[') && s.ends_with(']') {
        &s[1..s.len() - 1]
    } else {
        s
    };
    inner
        .split(',')
        .filter_map(|v| v.trim().parse::<u64>().ok())
        .collect()
}

/// Parse a list of strings as u64 issue numbers, ignoring invalid entries.
fn parse_issue_numbers(values: &[String]) -> Vec<u64> {
    values
        .iter()
        .filter_map(|v| v.trim().parse::<u64>().ok())
        .collect()
}

fn set_field(fm: &mut Frontmatter, key: &str, values: &[String]) {
    match key {
        "files" => fm.files = values.to_vec(),
        "db_tables" => fm.db_tables = values.to_vec(),
        // Dedupe at parse time (order-preserving): duplicate `depends_on`
        // entries used to inflate edge counts and emit doubled mermaid edges.
        "depends_on" => {
            let mut seen = std::collections::HashSet::new();
            fm.depends_on = values
                .iter()
                .filter(|v| seen.insert((*v).clone()))
                .cloned()
                .collect();
        }
        "implements" => fm.implements = parse_issue_numbers(values),
        "tracks" => fm.tracks = parse_issue_numbers(values),
        "lifecycle_log" => fm.lifecycle_log = values.to_vec(),
        _ => {}
    }
}

/// Check if a ### header describes exported symbols (case-insensitive).
/// Matches headers containing "Exported", "Exports", "Export", or "Public" as keywords.
/// Examples that match:
///   "### Exported Functions", "### TypeScript Exports", "### Exports",
///   "### Public Types", "### Export Functions", "### Exported Symbols"
/// Examples that do NOT match:
///   "### API Endpoints", "### Component API", "### Configuration",
///   "### Internal Functions", "### Route Handlers"
pub fn is_export_header(header: &str) -> bool {
    let lower = header.to_ascii_lowercase();
    EXPORT_HEADER_RE.is_match(&lower)
}

/// Matches export-describing headers using word boundaries.
/// Catches "Exported", "Exports", "Export", "Public" but NOT "Unexported".
static EXPORT_HEADER_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bexport(?:ed|s)?\b|\bpublic\b").unwrap());

/// Captures one complete, nonempty inline-code span occupying the first table
/// cell. Extractors own symbol spelling, so this intentionally does not impose
/// an identifier character allowlist. Requiring the closing backtick and cell
/// delimiter prevents prose and later-column code spans from becoming exports.
static TABLE_ROW_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[ \t]{0,3}\|\s*`([^`\r\n]+)`\s*\|").unwrap());

static METHOD_HEADER_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^####\s+.*(?:Methods|Constructor|Properties)").unwrap());

/// Replace every line inside a fenced code block (and the fence lines) with
/// spaces of the same byte length, preserving newlines so both line numbers
/// and byte offsets still line up with the original.
///
/// Public API tables, `###` subsection splits, and `--fix` heading scans all
/// walk Markdown. A fenced example that happens to look like a table row or a
/// `### Exported Functions` heading is quoted text, not the contract —
/// counting those backticks as documented exports let a spec pass `--strict`
/// at 100% documented with an empty real table. `--fix` uses the blanked
/// offsets as indexes into the original, so the blanking must not shrink.
pub(crate) fn blank_fenced_code(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut open_fence: Option<(char, usize)> = None;
    for line in body.split_inclusive('\n') {
        let content = line.strip_suffix('\n').unwrap_or(line);
        let had_newline = line.ends_with('\n');
        // A line indented four or more spaces (or a tab) is content under CommonMark, never
        // a fence delimiter (#768): an indented ``` must not open a phantom fence. Inside an
        // open fence it is blanked as content, like every other fenced line.
        let indented = content.starts_with("    ") || content.starts_with('\t');
        let trimmed = content.trim_start();
        let marker = if indented {
            None
        } else {
            ['`', '~'].into_iter().find_map(|c| {
                let run = trimmed.chars().take_while(|ch| *ch == c).count();
                (run >= 3).then_some((c, run))
            })
        };
        let blank_line = |out: &mut String| {
            out.extend(std::iter::repeat_n(' ', content.len()));
            if had_newline {
                out.push('\n');
            }
        };
        match (open_fence, marker) {
            (Some((open_char, open_len)), Some((c, len)))
                if c == open_char && len >= open_len && trimmed[len..].trim().is_empty() =>
            {
                open_fence = None;
                blank_line(&mut out);
                continue;
            }
            (Some(_), _) => {
                blank_line(&mut out);
                continue;
            }
            (None, Some(open)) => {
                open_fence = Some(open);
                blank_line(&mut out);
                continue;
            }
            (None, None) => {}
        }
        out.push_str(content);
        if had_newline {
            out.push('\n');
        }
    }
    debug_assert_eq!(out.len(), body.len());
    out
}

/// Extract symbol names from the spec's Public API section.
/// Only extracts the FIRST nonempty backtick-quoted symbol in each table row.
/// Skips class method sub-tables.
pub fn get_spec_symbols(body: &str) -> Vec<String> {
    let mut symbols = collect_spec_symbols(body);
    // Deduplicate while preserving order
    let mut seen = HashSet::new();
    symbols.retain(|s| seen.insert(s.clone()));
    symbols
}

/// Symbols listed more than once in the Public API tables — duplicate rows
/// are almost always a paste error and were previously deduplicated silently.
pub(crate) fn get_duplicate_spec_symbols(body: &str) -> Vec<String> {
    let symbols = collect_spec_symbols(body);
    let mut seen = HashSet::new();
    let mut reported = HashSet::new();
    let mut duplicates = Vec::new();
    for symbol in symbols {
        if !seen.insert(symbol.clone()) && reported.insert(symbol.clone()) {
            duplicates.push(symbol);
        }
    }
    duplicates
}

fn collect_spec_symbols(body: &str) -> Vec<String> {
    let mut symbols = Vec::new();
    let body = blank_fenced_code(body);

    // Find the Public API section manually (no lookahead in Rust regex).
    // Use regex for exact line match — avoids false positives like "## Public API Overview".
    let api_start = match find_section_offset(&body, "Public API") {
        Some(pos) => pos,
        None => return symbols,
    };
    // Skip the "## Public API" line itself
    let after_header = match body[api_start..].find('\n') {
        Some(pos) => api_start + pos + 1,
        None => return symbols,
    };
    // Find the next ## heading (but not ### or deeper)
    let api_section = {
        let rest = &body[after_header..];
        match H2_RE.find(rest) {
            Some(m) => &rest[..m.start()],
            None => rest,
        }
    };

    // Split by ### headers
    let sub_sections: Vec<&str> = {
        let mut sections = Vec::new();
        let mut last = 0;
        for m in H3_RE.find_iter(api_section) {
            if m.start() > last {
                sections.push(&api_section[last..m.start()]);
            }
            last = m.start();
        }
        if last < api_section.len() {
            sections.push(&api_section[last..]);
        }
        sections
    };

    for sub in sub_sections {
        // Check header — skip leading blank lines from the split
        let header = sub
            .lines()
            .map(|l| l.trim())
            .find(|l| !l.is_empty())
            .unwrap_or("");

        // Allowlist: only validate tables under ### headers that describe exports.
        // Accepted patterns (case-insensitive):
        //   - "### Exported Functions", "### Exported Types" (contains "Exported")
        //   - "### TypeScript Exports", "### Exports" (contains "Exports")
        //   - "### Public Functions", "### Public Types" (contains "Public")
        //   - "### Exported Symbols", "### Export Types" (contains "Export")
        // Tables directly under ## Public API (no ### header) are also validated.
        // Everything else (### API Endpoints, ### Component API, ### Route Handlers,
        // ### Configuration, ### Internal Functions, etc.) is informational only.
        if header.starts_with("### ") && !is_export_header(header) {
            continue;
        }

        let mut in_method_subsection = false;

        for line in sub.lines() {
            // Skip #### sub-tables for class methods/constructors/properties
            if METHOD_HEADER_RE.is_match(line) {
                in_method_subsection = true;
                continue;
            }
            if line.starts_with("### ") {
                in_method_subsection = false;
            }
            if in_method_subsection {
                continue;
            }

            if let Some(symbol) = api_table_row_symbol(line) {
                symbols.push(symbol.to_string());
            }
        }
    }

    symbols
}

/// Extract the first backtick-quoted symbol from EVERY table row in the
/// Public API section, including informational subsections that
/// `get_spec_symbols` skips (e.g. "### API Endpoints", "### Functions").
/// `check --fix` uses this to avoid appending a duplicate row for a symbol
/// that a human already documented under a non-export heading.
pub fn get_all_api_table_symbols(body: &str) -> Vec<String> {
    let mut symbols = Vec::new();
    let body = blank_fenced_code(body);

    let api_start = match find_section_offset(&body, "Public API") {
        Some(pos) => pos,
        None => return symbols,
    };
    let after_header = match body[api_start..].find('\n') {
        Some(pos) => api_start + pos + 1,
        None => return symbols,
    };
    let rest = &body[after_header..];
    let api_section = match H2_RE.find(rest) {
        Some(m) => &rest[..m.start()],
        None => rest,
    };

    for line in api_section.lines() {
        if let Some(symbol) = api_table_row_symbol(line) {
            symbols.push(symbol.to_string());
        }
    }

    let mut seen = HashSet::new();
    symbols.retain(|s| seen.insert(s.clone()));
    symbols
}

/// Return the complete inline-code symbol from the first cell of a Markdown
/// table row. Leading or trailing whitespace inside the code span is rejected
/// because extractor symbols never contain it; internal spaces remain valid.
fn api_table_row_symbol(line: &str) -> Option<&str> {
    let symbol = TABLE_ROW_RE.captures(line)?.get(1)?.as_str();
    (!symbol.trim().is_empty() && symbol == symbol.trim()).then_some(symbol)
}

/// Check which required sections are missing from the spec body.
pub fn get_missing_sections(body: &str, required_sections: &[String]) -> Vec<String> {
    let mut missing = Vec::new();
    for section in required_sections {
        let re = section_heading_re(section);
        if !re.is_match(body) {
            missing.push(section.clone());
        }
    }
    missing
}

/// For each required section that is missing an exact heading, check whether
/// a near-miss `## Heading` exists (edit distance ≤ 2, case-insensitive).
/// Returns `(required_name, actual_heading_in_body)` pairs.
pub fn get_near_miss_sections(body: &str, required_sections: &[String]) -> Vec<(String, String)> {
    let headings: Vec<String> = ANY_H2_RE
        .captures_iter(body)
        .map(|cap| cap.get(1).unwrap().as_str().to_string())
        .collect();

    let missing = get_missing_sections(body, required_sections);
    let mut near_misses = Vec::new();
    for section in &missing {
        let section_lower = section.to_ascii_lowercase();
        if let Some(nearest) = headings
            .iter()
            .map(|h| (h, levenshtein(&h.to_ascii_lowercase(), &section_lower)))
            .filter(|(_, d)| *d > 0 && *d <= 2)
            .min_by_key(|(_, d)| *d)
            .map(|(h, _)| h.clone())
        {
            near_misses.push((section.clone(), nearest));
        }
    }
    near_misses
}

// ─── Stub/Placeholder Detection ─────────────────────────────────────────

/// Common stub phrases that indicate a section has no real content.
const STUB_PHRASES: &[&str] = &[
    "tbd",
    "tbd.",
    "to be determined",
    "to be defined",
    "to be documented",
    "coming soon",
    "n/a",
    "n/a.",
    "not applicable",
    "todo",
    "todo.",
    "placeholder",
    "fill in",
    "add content",
    "describe here",
    "write here",
    "...",
    "\u{2026}", // ellipsis character
    // Generator scaffold placeholder text (emitted by `new`/`generate`/`scaffold`/
    // `add-spec`/`import`). A section containing only these lines is unfinished
    // draft content, not real documentation — treat it as a stub so scoring and
    // validation don't grade the tool's own placeholders as complete.
    "document this module's responsibility, inputs, outputs, and ownership boundaries.",
    "document this package's responsibility, inputs, outputs, and ownership boundaries.",
    "define an invariant that must remain true for supported inputs.",
    "1. define an invariant that must remain true for supported inputs.",
    "### scenario: core behavior",
    "### scenario: imported behavior",
    "**given** precondition",
    "**when** action",
    "**then** result",
    "list runtime dependencies and the specific symbols, services, or data they provide.",
];

/// Stock sentences emitted verbatim by `specsync new` / `generate` scaffolds.
/// They read like prose but are pure template — a spec consisting of them is
/// an untouched scaffold, not documentation (#441).
const SCAFFOLD_BOILERPLATE_PREFIXES: &[&str] = &[
    "document this module's responsibility",
    "list runtime dependencies and the specific symbols",
    "define an invariant that must remain true",
    "**given** precondition",
    "**when** action",
    "**then** result",
];

/// Strip list markers (`- `, `* `, `> `, `1. `) from the start of a line.
fn strip_list_marker(mut s: &str) -> &str {
    s = s.trim();
    for marker in ["- ", "* ", "> "] {
        if let Some(rest) = s.strip_prefix(marker) {
            s = rest.trim_start();
        }
    }
    let digits = s.len() - s.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    if digits > 0 && s[digits..].starts_with(". ") {
        s = s[digits + 2..].trim_start();
    }
    s
}

/// Check if a line is verbatim scaffold boilerplate (case-insensitive).
pub(crate) fn is_boilerplate_line(line: &str) -> bool {
    let lower = strip_list_marker(line).to_ascii_lowercase();
    SCAFFOLD_BOILERPLATE_PREFIXES
        .iter()
        .any(|p| lower.starts_with(p))
}

/// Check if a line is a stub/placeholder (case-insensitive).
fn is_stub_line(line: &str) -> bool {
    let t = strip_list_marker(line);
    let lower = t.to_ascii_lowercase();
    STUB_PHRASES.contains(&lower.as_str()) || is_boilerplate_line(line)
}

/// Find the byte offset of an exact `## Section` heading line.
/// Anchored to start-of-line, tolerates trailing whitespace.
/// Returns `None` if not found.
pub fn find_section_offset(body: &str, section: &str) -> Option<usize> {
    let re = section_heading_re(section);
    re.find(body).map(|m| m.start())
}

/// Return true iff `body` contains an exact `## Section` heading line.
pub fn body_has_section(body: &str, section: &str) -> bool {
    find_section_offset(body, section).is_some()
}

/// Check if a specific section has meaningful (non-stub) content.
pub fn section_has_content(body: &str, section: &str) -> bool {
    let header = format!("## {section}");
    let start = match find_section_offset(body, section) {
        Some(s) => s,
        None => return false,
    };
    let after = start + header.len();
    let rest = &body[after..];
    let end = rest.find("\n## ").unwrap_or(rest.len());
    let section_body = rest[..end].trim();

    // Filter to meaningful lines (not empty, not HTML comments, not table separators)
    let content_lines: Vec<&str> = section_body
        .lines()
        .filter(|l| {
            let t = l.trim();
            !t.is_empty()
                && !t.starts_with("<!--")
                && !t.ends_with("-->")
                && !t.starts_with("|--")
                && !t.starts_with("| -")
                && !t.contains("<!-- TODO")
        })
        .collect();

    if content_lines.is_empty() {
        return false;
    }

    // If ALL content lines are stubs, section is not meaningful
    let non_stub_count = content_lines.iter().filter(|l| !is_stub_line(l)).count();

    // A table header + separator with no data rows is not meaningful content
    // Header rows have column names, separator rows have dashes (|---|---|)
    let table_lines: Vec<&&str> = content_lines
        .iter()
        .filter(|l| l.trim().starts_with('|'))
        .collect();
    let non_table_lines = content_lines.len() - table_lines.len();
    if non_table_lines == 0 && !table_lines.is_empty() {
        // All content is table rows — check if there are any data rows
        // (rows that aren't header separators like |---|---|)
        let data_rows = table_lines
            .iter()
            .filter(|l| {
                let t = l.trim().trim_start_matches('|').trim_end_matches('|');
                // A separator row contains only dashes, spaces, pipes, and colons
                !t.chars()
                    .all(|c| c == '-' || c == ' ' || c == '|' || c == ':')
            })
            .count();
        // Need at least a header row AND a data row (so > 1 non-separator rows)
        if data_rows <= 1 {
            return false;
        }
    }

    non_stub_count > 0
}

/// Find sections that exist but contain only stub/placeholder content.
pub fn find_stub_sections(body: &str, required_sections: &[String]) -> Vec<String> {
    let mut stubs = Vec::new();
    for section in required_sections {
        if body_has_section(body, section) && !section_has_content(body, section) {
            stubs.push(section.clone());
        }
    }
    stubs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoted_block_list_items_and_scalars_are_unquoted() {
        // #545: a quoted entry resolved to the literal path `"src/auth.ts"`,
        // was reported as a missing source file, and then cascaded into a bogus
        // "documents X but no matching export found" — while frontmatter was
        // still reported valid, so nothing pointed at the quotes.
        let content = "---\nmodule: \"auth\"\nversion: 1\nstatus: 'active'\nfiles:\n  - \"src/auth.ts\"\n  - 'src/auth.utils.ts'\n  - src/plain.ts\ndepends_on:\n  - \"specs/types/types.spec.md\"\n---\n\n# Auth\n";
        let parsed = parse_frontmatter(content).unwrap();
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        assert_eq!(parsed.frontmatter.module.as_deref(), Some("auth"));
        assert_eq!(parsed.frontmatter.status.as_deref(), Some("active"));
        assert_eq!(
            parsed.frontmatter.files,
            vec![
                "src/auth.ts".to_string(),
                "src/auth.utils.ts".to_string(),
                "src/plain.ts".to_string(),
            ]
        );
        assert_eq!(
            parsed.frontmatter.depends_on,
            vec!["specs/types/types.spec.md".to_string()]
        );
    }

    #[test]
    fn quoted_entry_keeps_a_trailing_comment_out_of_the_path() {
        let content =
            "---\nmodule: auth\nfiles:\n  - \"src/auth.ts\" # the main file\n---\n\n# Auth\n";
        let parsed = parse_frontmatter(content).unwrap();
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        assert_eq!(parsed.frontmatter.files, vec!["src/auth.ts".to_string()]);
    }

    #[test]
    fn a_hash_inside_a_quoted_path_is_not_a_comment() {
        let content = "---\nmodule: auth\nfiles:\n  - \"src/a#b.ts\"\n---\n\n# Auth\n";
        let parsed = parse_frontmatter(content).unwrap();
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        assert_eq!(parsed.frontmatter.files, vec!["src/a#b.ts".to_string()]);
    }

    #[test]
    fn an_unterminated_quote_is_an_error_not_a_literal_path() {
        // Silently keeping the literal is how #545 stayed invisible; fail loudly
        // instead, matching flow-style list behavior.
        let content = "---\nmodule: auth\nfiles:\n  - \"src/auth.ts\n---\n\n# Auth\n";
        let parsed = parse_frontmatter(content).unwrap();
        assert!(
            parsed
                .errors
                .iter()
                .any(|error| error.contains("unterminated quoted string")),
            "{:?}",
            parsed.errors
        );
        assert!(parsed.frontmatter.files.is_empty());
    }

    #[test]
    fn flow_style_lists_still_unquote_their_own_items() {
        let content =
            "---\nmodule: auth\nfiles: [\"src/a.ts\", 'src/b.ts', src/c.ts]\n---\n\n# Auth\n";
        let parsed = parse_frontmatter(content).unwrap();
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        assert_eq!(
            parsed.frontmatter.files,
            vec![
                "src/a.ts".to_string(),
                "src/b.ts".to_string(),
                "src/c.ts".to_string()
            ]
        );
    }

    #[test]
    fn test_parse_frontmatter_basic() {
        let content = "---\nmodule: auth\nversion: 1\nstatus: active\nfiles:\n  - src/auth.ts\ndb_tables: []\ndepends_on: []\n---\n\n# Auth\n\n## Purpose\n";
        let parsed = parse_frontmatter(content).unwrap();
        assert_eq!(parsed.frontmatter.module.as_deref(), Some("auth"));
        assert_eq!(parsed.frontmatter.version.as_deref(), Some("1"));
        assert_eq!(parsed.frontmatter.status.as_deref(), Some("active"));
        assert_eq!(parsed.frontmatter.files, vec!["src/auth.ts"]);
        assert!(parsed.frontmatter.db_tables.is_empty());
    }

    #[test]
    fn test_scalar_depends_on_normalized_to_list() {
        // Regression (#419): a scalar `depends_on: alpha` was silently dropped,
        // disabling the dependency edge with no diagnostic.
        let content = "---\nmodule: beta\nversion: 1\nstatus: active\nfiles: []\ndepends_on: alpha\n---\n\n# Beta\n";
        let parsed = parse_frontmatter(content).unwrap();
        assert_eq!(parsed.frontmatter.depends_on, vec!["alpha"]);
    }

    #[test]
    fn test_inline_bracket_depends_on_parsed() {
        let content = "---\nmodule: beta\ndepends_on: [alpha, gamma]\n---\n\n# Beta\n";
        let parsed = parse_frontmatter(content).unwrap();
        assert_eq!(parsed.frontmatter.depends_on, vec!["alpha", "gamma"]);
    }

    #[test]
    fn test_duplicate_depends_on_deduped() {
        // Regression (#419): duplicate entries inflated edge counts and doubled
        // mermaid edges.
        let content = "---\nmodule: beta\ndepends_on:\n  - alpha\n  - alpha\n  - gamma\n  - alpha\n---\n\n# Beta\n";
        let parsed = parse_frontmatter(content).unwrap();
        assert_eq!(parsed.frontmatter.depends_on, vec!["alpha", "gamma"]);
    }

    #[test]
    fn test_scaffold_boilerplate_detected() {
        // Regression (#441): an untouched `specsync new` scaffold must not
        // count as placeholder-free, meaningful content.
        assert!(is_boilerplate_line(
            "Document this module's responsibility, inputs, outputs, and ownership boundaries."
        ));
        assert!(is_boilerplate_line("- **Given** precondition"));
        assert!(is_boilerplate_line(
            "1. Define an invariant that must remain true for supported inputs."
        ));
        assert!(!is_boilerplate_line("Handles authentication tokens."));
    }

    #[test]
    fn test_strip_yaml_comment() {
        assert_eq!(strip_yaml_comment("active"), "active");
        assert_eq!(strip_yaml_comment("active # this is the status"), "active");
        assert_eq!(
            strip_yaml_comment("value #no-space-means-not-comment"),
            "value #no-space-means-not-comment"
        );
        assert_eq!(
            strip_yaml_comment("[42, 57] # issue list"),
            "[42, 57] # issue list"
        ); // brackets preserved
        assert_eq!(
            strip_yaml_comment("\"quoted # value\""),
            "\"quoted # value\""
        ); // quotes preserved
        assert_eq!(strip_yaml_comment("value #"), "value");
    }

    #[test]
    fn test_parse_frontmatter_inline_comments() {
        let content = "---\nmodule: auth # the auth module\nversion: 1 # initial\nstatus: active # current status\nfiles:\n  - src/auth.ts # main file\n---\n\n# Auth\n";
        let parsed = parse_frontmatter(content).unwrap();
        assert_eq!(parsed.frontmatter.module.as_deref(), Some("auth"));
        assert_eq!(parsed.frontmatter.version.as_deref(), Some("1"));
        assert_eq!(parsed.frontmatter.status.as_deref(), Some("active"));
        assert_eq!(parsed.frontmatter.files, vec!["src/auth.ts"]);
    }

    #[test]
    fn test_parse_frontmatter_leading_bom() {
        // A leading UTF-8 BOM must not break frontmatter parsing: the spec is valid,
        // the invisible byte just precedes the opening `---`.
        let content = "\u{feff}---\nmodule: auth\nversion: 1\nstatus: active\nfiles:\n  - src/auth.ts\ndb_tables: []\ndepends_on: []\n---\n\n# Auth\n\n## Purpose\n";
        let parsed = parse_frontmatter(content).expect("BOM-prefixed frontmatter should parse");
        assert_eq!(parsed.frontmatter.module.as_deref(), Some("auth"));
        assert_eq!(parsed.frontmatter.files, vec!["src/auth.ts"]);
        // The body is BOM-free (the strip happens before the split).
        assert!(
            parsed.body.starts_with("\n# Auth"),
            "body: {:?}",
            parsed.body
        );
        assert!(!parsed.body.contains('\u{feff}'));

        // Repeated leading BOMs are also tolerated (trim_start_matches).
        let doubled = format!("\u{feff}{content}");
        let parsed2 = parse_frontmatter(&doubled).expect("repeated-BOM frontmatter should parse");
        assert_eq!(parsed2.frontmatter.module.as_deref(), Some("auth"));
    }

    #[test]
    fn test_parse_frontmatter_bom_only_leading() {
        // Only a *leading* BOM is stripped; a U+FEFF elsewhere in the content is
        // real (zero-width no-break space) and must be preserved.
        let content =
            "---\nmodule: a\nfiles:\n  - src/a.ts\n---\n\n# A\n\nZero\u{feff}width in body.\n";
        let parsed = parse_frontmatter(content).unwrap();
        assert_eq!(parsed.frontmatter.module.as_deref(), Some("a"));
        assert!(
            parsed.body.contains('\u{feff}'),
            "a non-leading BOM must be preserved"
        );
    }

    #[test]
    fn test_parse_frontmatter_tabs_and_whitespace() {
        // Tabs used for indentation instead of spaces
        let content = "---\nmodule: auth\nversion: 1\nstatus: active\nfiles:\n\t- src/auth.ts\n\t- src/auth.utils.ts\n---\n\n# Auth\n";
        let parsed = parse_frontmatter(content).unwrap();
        assert_eq!(
            parsed.frontmatter.files,
            vec!["src/auth.ts", "src/auth.utils.ts"]
        );
    }

    #[test]
    fn test_parse_frontmatter_trailing_spaces() {
        let content = "---\nmodule: auth   \nversion: 1  \nstatus: active  \nfiles:\n  - src/auth.ts   \n---\n\n# Auth\n";
        let parsed = parse_frontmatter(content).unwrap();
        assert_eq!(parsed.frontmatter.module.as_deref(), Some("auth"));
        assert_eq!(parsed.frontmatter.files, vec!["src/auth.ts"]);
    }

    #[test]
    fn test_parse_frontmatter_missing() {
        let content = "# No frontmatter here\n\nJust markdown.";
        assert!(parse_frontmatter(content).is_none());
    }

    // The shipped Windows defect (#696): `FRONTMATTER_RE` is `^---\n(.*?)\n---\n(.*)$`, LF-only,
    // and 18 of the 39 call sites outside this module hand it unnormalized bytes. On a clone with
    // `core.autocrlf=true` this returned `None` for every spec in the project, which `view.rs`
    // reports as "Cannot parse frontmatter".
    //
    // Discriminates: before normalization landed here, `parse_frontmatter` returned `None` and
    // the `expect` failed.
    #[test]
    fn test_parse_frontmatter_crlf_document() {
        let content = "---\r\nmodule: auth\r\nversion: 1\r\nstatus: active\r\nfiles:\r\n  - src/auth.ts\r\n---\r\n\r\n# Auth\r\n\r\n## Purpose\r\n";

        let parsed = parse_frontmatter(content).expect("a CRLF spec must parse");

        assert_eq!(parsed.frontmatter.module.as_deref(), Some("auth"));
        assert_eq!(parsed.frontmatter.version.as_deref(), Some("1"));
        assert_eq!(parsed.frontmatter.status.as_deref(), Some("active"));
        // A trailing `\r` on a list item would resolve as the literal path "src/auth.ts\r",
        // reported as a missing source file — the cascade #696 describes for quoted paths.
        assert_eq!(parsed.frontmatter.files, vec!["src/auth.ts"]);
        // Callers index, split and compare the body as if it were LF, so it must be LF.
        assert!(
            !parsed.body.contains('\r'),
            "body must be LF-only, got: {:?}",
            parsed.body
        );
    }

    // The discriminating fixture #696 names: CRLF **and** a leading BOM **and** a horizontal rule
    // in the body. No single implementation handled all three, and each one alone is survivable —
    // it is the combination that separates a correct reader from one that merely looks correct.
    #[test]
    fn test_parse_frontmatter_crlf_with_bom_and_body_horizontal_rule() {
        let content = "\u{feff}---\r\nmodule: auth\r\nversion: 1\r\n---\r\n\r\n# Auth\r\n\r\nFirst.\r\n\r\n---\r\n\r\nSecond.\r\n";

        let parsed =
            parse_frontmatter(content).expect("CRLF + BOM frontmatter must parse (#696 fixture)");

        assert_eq!(parsed.frontmatter.module.as_deref(), Some("auth"));
        assert!(!parsed.body.contains('\u{feff}'));
        // The rule is body content. Ending frontmatter at the *next* `---` anywhere in the
        // document would swallow "First." and leave prose nobody can tell from prose never written.
        assert!(parsed.body.contains("First."), "body: {:?}", parsed.body);
        assert!(parsed.body.contains("Second."), "body: {:?}", parsed.body);
    }

    // Honest label: this is the CONTROL for the two tests above. An LF document must take the
    // borrowed, zero-allocation path and be byte-identical to what it produced before, otherwise
    // the guard is doing work on every spec in the repository.
    #[test]
    fn test_parse_frontmatter_lf_body_is_unchanged_by_the_crlf_guard() {
        let content = "---\nmodule: auth\nversion: 1\n---\n\n# Auth\n\nFirst.\n\n---\n\nSecond.\n";

        let parsed = parse_frontmatter(content).expect("LF spec parses");

        assert_eq!(parsed.frontmatter.module.as_deref(), Some("auth"));
        assert_eq!(parsed.body, "\n# Auth\n\nFirst.\n\n---\n\nSecond.\n");
    }

    // A lone `\r` is not a line ending we produce and is not what `replace("\r\n", "\n")` targets;
    // it is real content. Pinned so the guard is never "simplified" into stripping every `\r`.
    #[test]
    fn test_parse_frontmatter_preserves_a_lone_carriage_return_in_the_body() {
        let content = "---\nmodule: auth\n---\n\nprogress\rbar\n";

        let parsed = parse_frontmatter(content).expect("parses");

        assert!(
            parsed.body.contains("progress\rbar"),
            "a lone CR is content, got: {:?}",
            parsed.body
        );
    }

    // Honest label: this is a CHARACTERIZATION test, not a discriminator for the canonical
    // stripper. Its body is byte-identical to the `change::strip_frontmatter` this promoted, so
    // it passes against that implementation too; it is RED only against `view::strip_frontmatter`.
    // It pins the promoted behaviour so a future edit cannot quietly regress it.
    //
    // The canonical stripper (#696), on the six axes that separated the five implementations it
    // replaces. Each case names the implementation it discriminates against.
    #[test]
    fn test_strip_frontmatter_all_six_axes() {
        // LF — the baseline every implementation got right.
        assert_eq!(
            strip_frontmatter("---\nmodule: a\n---\n\n## Purpose\n"),
            "\n## Purpose\n"
        );

        // CRLF — `view::strip_frontmatter` and `parser`'s regex were LF-only.
        assert_eq!(
            strip_frontmatter("---\r\nmodule: a\r\n---\r\n\r\n## Purpose\r\n"),
            "\r\n## Purpose\r\n"
        );

        // BOM — hides the opening delimiter from a bare `strip_prefix("---")`.
        assert_eq!(
            strip_frontmatter("\u{feff}---\nmodule: a\n---\n\n## Purpose\n"),
            "\n## Purpose\n"
        );

        // Unterminated frontmatter — keep the whole document rather than guess where it ended.
        let unterminated = "---\nmodule: a\nstill open\n";
        assert_eq!(strip_frontmatter(unterminated), unterminated);

        // Closing delimiter at EOF, with no trailing newline — `view::strip_frontmatter` searched
        // for `"\n---\n"` and so refused this, leaving the YAML block on screen.
        assert_eq!(strip_frontmatter("---\nmodule: a\n---"), "");

        // A horizontal rule in the body — `change::strip_yaml_frontmatter` scanned for `\n---\n`
        // across the WHOLE document before trying `\r\n---\r\n`, so this exact CRLF-body/LF-rule
        // shape silently deleted everything above the rule.
        let mixed = "---\r\nmodule: a\r\n---\r\n\r\nKeep me.\r\n\n---\n\nAnd me.\r\n";
        let body = strip_frontmatter(mixed);
        assert!(body.contains("Keep me."), "body: {body:?}");
        assert!(body.contains("And me."), "body: {body:?}");
        assert!(!body.contains("module: a"), "body: {body:?}");
    }

    // Honest label: this is the CONTROL for the stripper. A document with no frontmatter at all
    // must come back untouched, rules and all — otherwise "strip frontmatter" becomes
    // "delete everything before the first horizontal rule", which is what two of the five
    // implementations this replaces actually did.
    #[test]
    fn test_strip_frontmatter_keeps_a_document_that_has_none() {
        let text = "# Notes\n\nFirst.\n\n---\n\nSecond.\n\n---\n\nThird.\n";

        assert_eq!(strip_frontmatter(text), text);
    }

    // Honest label: DISCRIMINATOR for #716, both directions of the same one-character mistake.
    //
    // An OPENER padded with a trailing space was not a delimiter, so the document came back whole
    // and its YAML read as body prose — which is how `change`'s completeness gate approved an
    // artifact with nothing written in it. A CLOSER padded the same way was walked past, so the
    // scan stopped at the first horizontal rule in the BODY and deleted the prose above it.
    //
    // Discriminates: on the unfixed binary the opener case returns the whole document, and the
    // closer case returns "\nMore prose.\n" — "Real prose." simply gone.
    #[test]
    fn test_strip_frontmatter_accepts_a_delimiter_padded_with_trailing_whitespace() {
        assert_eq!(
            strip_frontmatter("---  \nchange: CHG-1\nartifact: design\n---\n"),
            "",
            "a padded OPENER must open the block, or its YAML counts as prose"
        );

        let padded_closer = "---\nspec: a.spec.md\n---  \n\nReal prose.\n\n---\n\nMore prose.\n";
        let body = strip_frontmatter(padded_closer);
        assert!(
            body.contains("Real prose.") && body.contains("More prose."),
            "a padded CLOSER must end the block, not send the scan into the body: {body:?}"
        );
        assert!(!body.contains("spec: a.spec.md"), "body: {body:?}");

        // Tabs and a CRLF ending are the same shape and get the same answer.
        assert_eq!(
            strip_frontmatter("---\t\r\nspec: a.spec.md\r\n--- \t\r\n\r\nBody.\r\n"),
            "\r\nBody.\r\n"
        );
    }

    // Honest label: CONTROL, and it passes on the unfixed binary too — that is the point. It pins
    // the half of the delimiter rule that must NOT loosen.
    //
    // `----` and `--- x` are legal Markdown: a thematic break, and a break followed by text. A
    // document that opens with one is a document, not frontmatter. If a future edit "generalises"
    // the trailing-whitespace tolerance into "starts with three dashes", every one of these
    // becomes an opener, the scan runs forward to the next rule, and the prose in between is
    // deleted — the exact failure this reader exists to prevent, and the one that reads like
    // prose nobody ever wrote.
    #[test]
    fn test_strip_frontmatter_refuses_a_delimiter_that_is_not_three_dashes() {
        for opener in ["----", "--", "--- x", "---change: x", "  ---"] {
            let text = format!("{opener}\n\nReal prose.\n\n---\n\nMore prose.\n");
            assert_eq!(
                strip_frontmatter(&text),
                text,
                "`{opener}` must not open frontmatter"
            );
        }

        // The same rule at the closing end: an unterminated block keeps the whole document rather
        // than ending at a four-dash rule further down.
        let unterminated = "---\nspec: a.spec.md\n----\n\nReal prose.\n";
        assert_eq!(strip_frontmatter(unterminated), unterminated);
    }

    // Honest label: DISCRIMINATOR for #716 in the sibling reader. `strip_frontmatter` was the
    // site the report named; `parse_frontmatter` had the same padded-closer hole and a worse
    // consequence, because the over-long capture is handed to the YAML line parser as well as
    // truncating the body.
    //
    // Discriminates: on the unfixed binary `parsed.body` is "\nSecond.\n" — "First." deleted —
    // and `warnings` holds two "Ignoring malformed frontmatter line" entries naming `---` and
    // `First.`, body prose that was never frontmatter.
    #[test]
    fn test_parse_frontmatter_closes_on_a_delimiter_padded_with_trailing_whitespace() {
        let content =
            "---\nmodule: auth\nversion: 1\n---  \n\n# Auth\n\nFirst.\n\n---\n\nSecond.\n";

        let parsed = parse_frontmatter(content).expect("a padded closer still closes frontmatter");

        assert_eq!(parsed.frontmatter.module.as_deref(), Some("auth"));
        assert!(parsed.body.contains("First."), "body: {:?}", parsed.body);
        assert!(parsed.body.contains("Second."), "body: {:?}", parsed.body);
        assert!(
            parsed.warnings.is_empty(),
            "body prose must never reach the frontmatter line parser: {:?}",
            parsed.warnings
        );
    }

    // Honest label: DISCRIMINATOR for #716. Discriminates: on the unfixed binary this returns
    // `None`, which `view.rs` reports as "Cannot parse frontmatter" for a spec whose only defect
    // is a space an author cannot see.
    #[test]
    fn test_parse_frontmatter_opens_on_a_delimiter_padded_with_trailing_whitespace() {
        let parsed = parse_frontmatter("---  \nmodule: auth\nversion: 1\n---\n\n# Auth\n")
            .expect("a padded opener still opens frontmatter");

        assert_eq!(parsed.frontmatter.module.as_deref(), Some("auth"));
        assert_eq!(parsed.body, "\n# Auth\n");
    }

    // Honest label: DISCRIMINATOR for #716 in the third reader. `parse_checked_issue_references`
    // matched delimiters with its own pair of `strip_prefix`/`split_once` chains, which required
    // BOTH delimiters to carry the SAME line ending and neither to be padded.
    //
    // Discriminates: on the unfixed binary the padded-opener case is
    // `Err("missing or malformed YAML frontmatter")`, the padded-closer case is
    // `Err("invalid YAML frontmatter")` — body prose reached the YAML parser — and the
    // LF-opener/CRLF-closer case is `Err("missing or malformed YAML frontmatter")` for a document
    // whose references are right there.
    #[test]
    fn test_parse_checked_issue_references_uses_the_one_delimiter_rule() {
        assert_eq!(
            parse_checked_issue_references("---  \nimplements: [7]\n---\n\nBody.\n").unwrap(),
            (vec![7], vec![]),
            "a padded opener"
        );
        assert_eq!(
            parse_checked_issue_references(
                "---\nimplements: [7]\n---  \n\nBody.\n\n---\n\nMore.\n"
            )
            .unwrap(),
            (vec![7], vec![]),
            "a padded closer, with a horizontal rule below it in the body"
        );
        assert_eq!(
            parse_checked_issue_references("---\nimplements: [7]\r\n---\r\n\r\nBody.\r\n").unwrap(),
            (vec![7], vec![]),
            "delimiters need not agree with each other about line endings"
        );
    }

    // Honest label: CONTROL, and it passes on the unfixed binary too. Routing this reader through
    // the shared scan must not change WHICH documents it accepts beyond the delimiter shape.
    // An empty block was refused before — `split_once` could not produce one — and a block that
    // is a single blank line was accepted; both verdicts are inherited deliberately, so a later
    // "tidy-up" that collapses them has to argue for it.
    #[test]
    fn test_parse_checked_issue_references_keeps_its_empty_block_verdicts() {
        assert_eq!(
            parse_checked_issue_references("---\n---\n\nBody.\n").unwrap_err(),
            "missing or malformed YAML frontmatter"
        );
        assert_eq!(
            parse_checked_issue_references("---\n\n---\n\nBody.\n").unwrap(),
            (vec![], vec![])
        );
        assert_eq!(
            parse_checked_issue_references("# Notes\n\nNo frontmatter here.\n").unwrap_err(),
            "missing or malformed YAML frontmatter"
        );
    }

    // Honest label: DISCRIMINATOR, and the guard against this repository's most-repeated failure
    // — a fix landing at the site the report names while a parallel implementation survives.
    // Three readers in this module decide what a delimiter is; the rule is written twice, once as
    // `is_frontmatter_delimiter` and once inside `FRONTMATTER_RE`. This is what fails if they
    // ever drift.
    //
    // Discriminates: on the unfixed binary every padded row disagrees — `strip_frontmatter`
    // returns the document whole while the others error, or `strip_frontmatter` deletes body
    // prose while `parse_frontmatter` merely truncates it.
    #[test]
    fn all_frontmatter_readers_agree_on_what_a_delimiter_is() {
        // (opener, closer, is this frontmatter?)
        let cases = [
            ("---", "---", true),
            ("---  ", "---", true),
            ("---", "---  ", true),
            ("---\t", "--- \t", true),
            ("----", "---", false),
            ("---", "----", false),
            ("--- x", "---", false),
            ("  ---", "---", false),
        ];

        for (opener, closer, is_frontmatter) in cases {
            let text = format!("{opener}\nimplements: [7]\n{closer}\n\nBody prose.\n");
            let label = format!("opener {opener:?} / closer {closer:?}");

            assert_eq!(
                strip_frontmatter(&text) != text.as_str(),
                is_frontmatter,
                "strip_frontmatter disagrees for {label}"
            );
            assert_eq!(
                parse_frontmatter(&text).is_some(),
                is_frontmatter,
                "parse_frontmatter disagrees for {label}"
            );
            assert_eq!(
                parse_checked_issue_references(&text).is_ok(),
                is_frontmatter,
                "parse_checked_issue_references disagrees for {label}"
            );
        }
    }

    // Honest label: CHARACTERIZATION, and it passes on the unfixed binary — that is why it is
    // here. #696 made `parse_frontmatter` normalize whenever the document contains a `\r`, so a
    // document with LF frontmatter and a CRLF body now returns an LF body where it previously
    // returned CRLF. That change was correct and was never stated. Every consumer is read-only
    // analysis that never maps the body back to raw file bytes; the moment one does not, this
    // test is the record of what it was promised.
    #[test]
    fn test_parse_frontmatter_body_is_lf_even_when_only_the_body_is_crlf() {
        let parsed = parse_frontmatter("---\nmodule: auth\n---\n\r\n# Auth\r\n\r\nPara.\r\n")
            .expect("LF frontmatter parses");

        assert_eq!(parsed.body, "\n# Auth\n\nPara.\n");
        assert!(!parsed.body.contains('\r'));
    }

    #[test]
    fn test_get_missing_sections() {
        let body = "## Purpose\nSomething\n\n## Public API\nStuff\n";
        let required = vec![
            "Purpose".to_string(),
            "Public API".to_string(),
            "Invariants".to_string(),
        ];
        let missing = get_missing_sections(body, &required);
        assert_eq!(missing, vec!["Invariants"]);
    }

    #[test]
    fn test_get_spec_symbols() {
        let body = r#"## Purpose
Something

## Public API

### Exported Functions

| Function | Parameters | Returns | Description |
|----------|-----------|---------|-------------|
| `createAuth` | config: Config | Auth | Creates auth |
| `validateToken` | token: string | bool | Validates |

### Exported Types

| Type | Description |
|------|-------------|
| `AuthConfig` | Config type |

## Invariants
"#;
        let symbols = get_spec_symbols(body);
        assert_eq!(symbols, vec!["createAuth", "validateToken", "AuthConfig"]);
    }

    #[test]
    fn fenced_example_backticks_are_not_documented_exports() {
        let body = r#"## Public API

```markdown
| Export | Description |
|--------|-------------|
| `quotedLogin` | fenced example, not the contract |
```

### Exported Functions

| Function | Parameters | Returns | Description |
|----------|-----------|---------|-------------|
| `realLogin` | user: string | bool | Real export |
"#;
        assert_eq!(get_spec_symbols(body), vec!["realLogin"]);
        assert_eq!(get_all_api_table_symbols(body), vec!["realLogin"]);
    }

    #[test]
    fn fenced_exported_heading_is_not_a_public_api_subsection() {
        let body = r#"## Public API

```
### Exported Functions

| Function | Parameters | Returns | Description |
|----------|-----------|---------|-------------|
| `ghost` | | | quoted heading and row |
```

### Exported Functions

| Function | Parameters | Returns | Description |
|----------|-----------|---------|-------------|
| `real` | | | real row |
"#;
        assert_eq!(get_spec_symbols(body), vec!["real"]);
        assert_eq!(get_all_api_table_symbols(body), vec!["real"]);
        let blanked = blank_fenced_code(body);
        assert_eq!(blanked.len(), body.len());
        assert_eq!(
            blanked.matches("`ghost`").count(),
            0,
            "blank_fenced_code must remove fenced rows"
        );
    }

    // #768 (REQ-parser-004): a line indented four or more spaces, or by a tab, is content under
    // CommonMark, never a fence delimiter. Both sides of the rule, directly on the scanner.
    #[test]
    fn blank_fenced_code_treats_indented_fence_markers_as_content() {
        // Outside a fence an indented marker opens nothing: the table after it stays visible.
        for indent in ["    ", "\t"] {
            let body = format!("{indent}```\n| `real` | |\n");
            assert_eq!(
                blank_fenced_code(&body),
                body,
                "an indented fence marker outside a fence is content: {body:?}"
            );
        }
        // Inside an open fence an indented line is blanked like any fenced line, and an indented
        // marker does not close the fence: the row after it is still fenced.
        let body = "```\n    ```\n| `ghost` | |\n```\n| `real` | |\n";
        let blanked = blank_fenced_code(body);
        assert_eq!(blanked.len(), body.len());
        assert!(
            !blanked.contains("```") && !blanked.contains("`ghost`"),
            "the indented marker and the row after it stay inside the fence: {blanked:?}"
        );
        assert!(
            blanked.ends_with("| `real` | |\n"),
            "the real closing fence ends the block: {blanked:?}"
        );
    }

    #[test]
    fn test_get_spec_symbols_preserves_complete_punctuated_symbols() {
        let body = r#"## Public API

### Exported Symbols

| Symbol | Description |
|--------|-------------|
| `inputs.config` | Dotted YAML input |
| `inputs.working-directory` | Dotted and hyphenated YAML input |
| `outputs.atlas-enabled` | Dotted and hyphenated YAML output |
| `permissions.id-token` | Dotted and hyphenated permission |
| `jobs.deploy-atlas` | Dotted and hyphenated job |
| `login` | Ordinary identifier |
| `active?` | Predicate-style identifier |
| `save!` | Mutating identifier |
| `name_=` | Setter identifier |
| `setName:age:` | Objective-C selector |
| `~Widget` | C++ destructor |
| `map'` | Apostrophe identifier |
| `*global-var*` | Lisp identifier |
| `%+%` | R operator |
| `>>=` | Haskell or OCaml operator |
| `operator==` | C++ operator |
| `operator[]` | C++ subscript operator |
| `operator new` | C++ operator containing a space |
| `<|>` | Elixir or Scala operator containing a pipe |
| `!!!` | Punctuation-only operator |
| `MyApp.Auth` | Dotted module path |
| `módulo` | Unicode identifier |
| `with space` | Quoted atom or string export name |

## Invariants
"#;

        let expected = vec![
            "inputs.config",
            "inputs.working-directory",
            "outputs.atlas-enabled",
            "permissions.id-token",
            "jobs.deploy-atlas",
            "login",
            "active?",
            "save!",
            "name_=",
            "setName:age:",
            "~Widget",
            "map'",
            "*global-var*",
            "%+%",
            ">>=",
            "operator==",
            "operator[]",
            "operator new",
            "<|>",
            "!!!",
            "MyApp.Auth",
            "módulo",
            "with space",
        ];

        assert_eq!(get_spec_symbols(body), expected);
        assert_eq!(get_all_api_table_symbols(body), expected);
    }

    #[test]
    fn test_api_table_symbol_parser_rejects_empty_or_malformed_rows() {
        let body = r#"## Public API

### Exported Symbols

| Symbol | Description |
|--------|-------------|
| `` | Empty code span |
| `   ` | Whitespace-only code span |
| `unterminated | Missing closing delimiter |
| plain | `laterColumn` |
| `trailing` text | Closing span does not occupy the cell |
This prose contains `proseSymbol` but is not a table row.
| `login` | Valid control row |

## Invariants
"#;

        assert_eq!(get_spec_symbols(body), vec!["login"]);
        assert_eq!(get_all_api_table_symbols(body), vec!["login"]);
    }

    #[test]
    fn test_get_spec_symbols_skips_non_exported_subsections() {
        let body = r#"## Public API

### Exported Functions

| Function | Parameters | Returns | Description |
|----------|-----------|---------|-------------|
| `authenticate` | token: string | User | Validates token |

### API Endpoints

| Endpoint | Method | Handler | Description |
|----------|--------|---------|-------------|
| `/login` | POST | `login` | Login route |
| `/logout` | POST | `logout` | Logout route |

### Component API

| Signal | Type | Description |
|--------|------|-------------|
| `activeTab` | string | Current tab |

### Route Handlers

| Handler | Description |
|---------|-------------|
| `registration_status` | Check registration |

### Exported Types

| Type | Description |
|------|-------------|
| `AuthConfig` | Config type |

### Configuration

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `timeout` | number | 30 | Request timeout |

### Internal Functions

| Function | Description |
|----------|-------------|
| `hashPassword` | Internal hashing |

## Invariants
"#;
        let symbols = get_spec_symbols(body);
        // Only symbols under "### Exported ..." subsections should be extracted
        assert_eq!(symbols, vec!["authenticate", "AuthConfig"]);
    }

    #[test]
    fn test_get_all_api_table_symbols_includes_informational_tables() {
        let body = r#"# Auth

## Public API

### Functions

| Function | Description |
|----------|-------------|
| `greet` | Says hello |

### API Endpoints

| Endpoint | Description |
|----------|-------------|
| `login` | Login route |

## Error Cases

| Condition | Behavior |
|-----------|----------|
| `OutsideApiSection` | Not collected |
"#;
        let symbols = get_all_api_table_symbols(body);
        // Tables under ANY ### heading within ## Public API count, but tables
        // in other ## sections do not.
        assert_eq!(symbols, vec!["greet", "login"]);
    }

    #[test]
    fn test_get_all_api_table_symbols_no_api_section() {
        assert!(get_all_api_table_symbols("# Title\n\n## Purpose\n\nText.\n").is_empty());
    }

    #[test]
    fn test_parse_frontmatter_implements_list() {
        let content = "---\nmodule: auth\nversion: 1\nstatus: active\nfiles:\n  - src/auth.ts\nimplements:\n  - 42\n  - 57\ntracks:\n  - 10\n---\n\n# Auth\n";
        let parsed = parse_frontmatter(content).unwrap();
        assert_eq!(parsed.frontmatter.implements, vec![42, 57]);
        assert_eq!(parsed.frontmatter.tracks, vec![10]);
    }

    #[test]
    fn test_parse_frontmatter_implements_inline() {
        let content = "---\nmodule: auth\nversion: 1\nstatus: active\nfiles:\n  - src/auth.ts\nimplements: [42, 57]\ntracks: [10]\n---\n\n# Auth\n";
        let parsed = parse_frontmatter(content).unwrap();
        assert_eq!(parsed.frontmatter.implements, vec![42, 57]);
        assert_eq!(parsed.frontmatter.tracks, vec![10]);
    }

    #[test]
    fn test_parse_frontmatter_empty_implements() {
        let content = "---\nmodule: auth\nversion: 1\nstatus: active\nfiles:\n  - src/auth.ts\nimplements: []\n---\n\n# Auth\n";
        let parsed = parse_frontmatter(content).unwrap();
        assert!(parsed.frontmatter.implements.is_empty());
        assert!(parsed.frontmatter.tracks.is_empty());
    }

    #[test]
    fn checked_issue_references_accept_normal_lists_and_inline_comments() {
        let content = "\
---
module: auth
implements:
  - 41
  - 42 # inline item comment
tracks: [43, 44] # inline list comment
---

# Auth
";

        assert_eq!(
            parse_checked_issue_references(content).unwrap(),
            (vec![41, 42], vec![43, 44])
        );

        let max = "---\nimplements: [18446744073709551615]\n---\n\n# Auth\n";
        assert_eq!(
            parse_checked_issue_references(max).unwrap(),
            (vec![u64::MAX], Vec::new())
        );
    }

    #[test]
    fn checked_issue_references_accept_crlf_frontmatter() {
        let content = "---\r\nmodule: auth\r\nimplements:\r\n  - 41\r\n  - 42 # inline item comment\r\ntracks: [43, 44]\r\n---\r\n\r\n# Auth\r\n";

        assert_eq!(
            parse_checked_issue_references(content).unwrap(),
            (vec![41, 42], vec![43, 44])
        );
    }

    #[test]
    fn checked_issue_references_keep_crlf_validation_strict() {
        for (content, expected) in [
            (
                "---\r\nmodule: auth\r\nimplements: [41]\r\nimplements: [42]\r\n---\r\n\r\n# Auth\r\n",
                DUPLICATE_IMPLEMENTS_ERROR,
            ),
            (
                "---\r\nmodule: auth\r\nextensions:\r\n  nested: [unterminated\r\n---\r\n\r\n# Auth\r\n",
                INVALID_YAML_FRONTMATTER_ERROR,
            ),
            (
                "---\r\nmodule: auth\r\ntracks: 42\r\n---\r\n\r\n# Auth\r\n",
                INVALID_TRACKS_SHAPE_ERROR,
            ),
        ] {
            assert_eq!(
                parse_checked_issue_references(content).unwrap_err(),
                expected
            );
        }
    }

    #[test]
    fn checked_issue_references_accept_yaml_trailing_commas() {
        let content = "---\nmodule: auth\nimplements: [42,]\ntracks: []\n---\n\n# Auth\n";

        assert_eq!(
            parse_checked_issue_references(content).unwrap(),
            (vec![42], Vec::new())
        );
    }

    #[test]
    fn checked_issue_references_reject_duplicate_keys() {
        for (content, expected) in [
            (
                "---\nmodule: auth\nimplements: [41]\nimplements: [42]\n---\n\n# Auth\n",
                DUPLICATE_IMPLEMENTS_ERROR,
            ),
            (
                "---\nmodule: auth\nextensions:\n  mode: one\n  mode: two\n---\n\n# Auth\n",
                DUPLICATE_YAML_KEY_ERROR,
            ),
        ] {
            assert_eq!(
                parse_checked_issue_references(content).unwrap_err(),
                expected
            );
        }
    }

    #[test]
    fn checked_issue_references_reject_invalid_known_values() {
        let cases = [
            ("implements:", INVALID_IMPLEMENTS_SHAPE_ERROR),
            ("implements: null", INVALID_IMPLEMENTS_SHAPE_ERROR),
            ("implements: 42", INVALID_IMPLEMENTS_SHAPE_ERROR),
            ("implements: [0]", INVALID_IMPLEMENTS_NUMBER_ERROR),
            ("implements: [-1]", INVALID_IMPLEMENTS_NUMBER_ERROR),
            (
                "implements: [18446744073709551616]",
                INVALID_IMPLEMENTS_NUMBER_ERROR,
            ),
            ("implements: [41, nope]", INVALID_IMPLEMENTS_NUMBER_ERROR),
            ("tracks:", INVALID_TRACKS_SHAPE_ERROR),
            ("tracks: null", INVALID_TRACKS_SHAPE_ERROR),
            ("tracks: [41, 0]", INVALID_TRACKS_NUMBER_ERROR),
        ];

        for (field, expected) in cases {
            let content = format!("---\nmodule: auth\n{field}\n---\n\n# Auth\n");
            let result = parse_checked_issue_references(&content);
            assert!(
                result.is_err(),
                "expected rejection for {field}: {result:?}"
            );
            assert_eq!(
                result.unwrap_err(),
                expected,
                "unexpected result for {field}"
            );
        }
    }

    #[test]
    fn checked_issue_references_ignore_nested_extensions_and_block_scalars() {
        let content = "\
---
module: auth
extensions:
  implements: [900]
  nested:
    tracks: invalid
extension_sequence:
  - implements: [901]
    tracks: [902]
notes: |
  implements: invalid
  tracks:
    - 903
folded: >
  tracks: [904]
implements: [41]
tracks: [42]
---

# Auth
";

        assert_eq!(
            parse_checked_issue_references(content).unwrap(),
            (vec![41], vec![42])
        );
    }

    #[test]
    fn checked_issue_references_reject_malformed_unknown_extensions() {
        let content = "---\nmodule: auth\nextensions:\n  nested: [unterminated\n---\n\n# Auth\n";

        assert_eq!(
            parse_checked_issue_references(content).unwrap_err(),
            INVALID_YAML_FRONTMATTER_ERROR
        );
    }

    #[test]
    fn checked_issue_references_reject_reviewer_reproducer_without_leaking_content() {
        let content = "\
---
module: auth
implements:
private_extension:
  secret: [reviewer-reproducer
---

# Auth
";

        let error = parse_checked_issue_references(content).unwrap_err();

        assert!(matches!(
            error.as_str(),
            INVALID_IMPLEMENTS_SHAPE_ERROR | INVALID_YAML_FRONTMATTER_ERROR
        ));
        assert!(!error.contains("reviewer-reproducer"));
        assert!(!error.contains("private_extension"));
    }

    #[test]
    fn test_is_export_header() {
        // Should match
        assert!(is_export_header("### Exported Functions"));
        assert!(is_export_header("### Exported Types"));
        assert!(is_export_header("### TypeScript Exports"));
        assert!(is_export_header("### Exports"));
        assert!(is_export_header("### Public Functions"));
        assert!(is_export_header("### Public Types"));
        assert!(is_export_header("### Export Types"));
        assert!(is_export_header("### Exported Symbols"));
        assert!(is_export_header("### exported functions")); // case-insensitive

        // Should NOT match
        assert!(!is_export_header("### API Endpoints"));
        assert!(!is_export_header("### Component API"));
        assert!(!is_export_header("### Route Handlers"));
        assert!(!is_export_header("### Configuration"));
        assert!(!is_export_header("### Internal Functions"));
        // Should NOT match — "unexported" contains "exported" as a substring
        assert!(!is_export_header("### Unexported Functions"));
        assert!(!is_export_header("### Unexported Types"));
    }

    #[test]
    fn test_body_has_section_exact_match() {
        let body = "## Purpose\nSome text\n\n## PurposeFoo\nOther text\n";
        assert!(body_has_section(body, "Purpose"));
        assert!(body_has_section(body, "PurposeFoo"));
        // "Purpose" should NOT match "PurposeFoo" and vice versa
        assert!(!body_has_section(body, "PurposeF"));
    }

    #[test]
    fn test_body_has_section_trailing_whitespace() {
        // Header with trailing whitespace in body should still match
        let body = "## Purpose   \nSome text\n";
        assert!(body_has_section(body, "Purpose"));
    }

    #[test]
    fn test_get_missing_sections_no_false_positives() {
        // "## Purpose" should not satisfy a requirement for "## PurposeFoo"
        let body = "## Purpose\nContent\n\n## Design\nContent\n";
        let missing = get_missing_sections(body, &["PurposeFoo".to_string()]);
        assert_eq!(missing, vec!["PurposeFoo"]);
        // But "Purpose" itself is present
        let missing = get_missing_sections(body, &["Purpose".to_string()]);
        assert!(missing.is_empty());
    }

    #[test]
    fn test_section_has_content_no_false_positives() {
        // "## Purpose" should not be used to satisfy "## PurposeFoo"
        let body = "## Purpose\nReal content here.\n\n## PurposeFoo\n\n";
        assert!(section_has_content(body, "Purpose"));
        assert!(!section_has_content(body, "PurposeFoo"));
    }

    #[test]
    fn test_get_spec_symbols_accepts_header_variations() {
        let body = r#"## Public API

### TypeScript Exports

| Function | Description |
|----------|-------------|
| `createAuth` | Creates auth |
| `validateToken` | Validates |

### Public Types

| Type | Description |
|------|-------------|
| `AuthConfig` | Config type |

### API Endpoints

| Endpoint | Method |
|----------|--------|
| `/login` | POST |

## Invariants
"#;
        let symbols = get_spec_symbols(body);
        // Should extract from "TypeScript Exports" and "Public Types" but not "API Endpoints"
        assert_eq!(symbols, vec!["createAuth", "validateToken", "AuthConfig"]);
    }

    #[test]
    fn test_get_spec_symbols_top_level_table() {
        // Tables directly under ## Public API (no ### header) should be validated
        let body = r#"## Public API

| Function | Parameters | Returns | Description |
|----------|-----------|---------|-------------|
| `helper` | input: string | string | Helps |

## Invariants
"#;
        let symbols = get_spec_symbols(body);
        assert_eq!(symbols, vec!["helper"]);
    }

    #[test]
    fn test_section_has_content_real() {
        let body = "## Purpose\nThis module handles authentication.\n\n## Invariants\n1. Tokens must be valid\n";
        assert!(section_has_content(body, "Purpose"));
        assert!(section_has_content(body, "Invariants"));
    }

    #[test]
    fn test_section_has_content_empty() {
        let body = "## Purpose\n\n## Invariants\n";
        assert!(!section_has_content(body, "Purpose"));
    }

    #[test]
    fn test_section_has_content_stub_tbd() {
        let body = "## Purpose\nTBD\n\n## Invariants\n- N/A\n";
        assert!(!section_has_content(body, "Purpose"));
        assert!(!section_has_content(body, "Invariants"));
    }

    #[test]
    fn test_section_has_content_stub_phrases() {
        let body =
            "## Purpose\nTo be determined\n\n## Error Cases\nComing soon\n\n## Dependencies\nTBD\n";
        assert!(!section_has_content(body, "Purpose"));
        assert!(!section_has_content(body, "Error Cases"));
        assert!(!section_has_content(body, "Dependencies"));
    }

    #[test]
    fn test_section_has_content_none_is_valid() {
        // "None." is legitimate content (e.g. "no dependencies")
        let body = "## Dependencies\nNone.\n";
        assert!(section_has_content(body, "Dependencies"));
    }

    #[test]
    fn test_section_has_content_table_header_only() {
        let body = "## Public API\n\n| Export | Description |\n|--------|-------------|\n\n## Invariants\n";
        assert!(!section_has_content(body, "Public API"));
    }

    #[test]
    fn test_section_has_content_table_with_data() {
        let body = "## Public API\n\n| Export | Description |\n|--------|-------------|\n| `foo` | Does things |\n\n## Invariants\n";
        assert!(section_has_content(body, "Public API"));
    }

    #[test]
    fn test_find_stub_sections() {
        let body = "## Purpose\nReal content here\n\n## Public API\nTBD\n\n## Invariants\nN/A\n\n## Error Cases\n| Condition | Behavior |\n|-----------|----------|\n| Bad input | Returns error |\n";
        let required = vec![
            "Purpose".to_string(),
            "Public API".to_string(),
            "Invariants".to_string(),
            "Error Cases".to_string(),
        ];
        let stubs = find_stub_sections(body, &required);
        assert_eq!(stubs, vec!["Public API", "Invariants"]);
    }

    #[test]
    fn test_find_stub_sections_none() {
        let body = "## Purpose\nReal content\n\n## Public API\n| Export | Desc |\n|--------|------|\n| `foo` | Bar |\n";
        let required = vec!["Purpose".to_string(), "Public API".to_string()];
        let stubs = find_stub_sections(body, &required);
        assert!(stubs.is_empty());
    }

    #[test]
    fn generator_placeholder_text_counts_as_stub() {
        // #421: the generators' own scaffold sentences are draft markers, not
        // real content — a section filled only with them is a stub.
        let body = "## Purpose\n\nDocument this module's responsibility, inputs, outputs, and ownership boundaries.\n\n## Invariants\n\n1. Define an invariant that must remain true for supported inputs.\n";
        assert!(!section_has_content(body, "Purpose"));
        assert!(!section_has_content(body, "Invariants"));

        let behavioral = "## Behavioral Examples\n\n### Scenario: Core behavior\n\n- **Given** precondition\n- **When** action\n- **Then** result\n";
        assert!(!section_has_content(behavioral, "Behavioral Examples"));

        // ...but real content is still real content.
        let real = "## Purpose\n\nAuthenticates users via OAuth2 and session tokens.\n";
        assert!(section_has_content(real, "Purpose"));
    }

    // --- REQ-parser-005: the parse memo is bounded by summed document bytes ---

    /// A valid, minimal spec document whose body is exactly `body_bytes` x's.
    fn memo_test_document(index: usize, body_bytes: usize) -> String {
        format!(
            "---\nmodule: memo-test-{index}\nversion: 1\nstatus: active\n---\n\n# Body\n{}",
            "x".repeat(body_bytes)
        )
    }

    /// A minimal parsed spec for memo tests.
    fn memo_test_parsed() -> ParsedSpec {
        ParsedSpec {
            frontmatter: Frontmatter::default(),
            body: String::new(),
            errors: Vec::new(),
            warnings: Vec::new(),
        }
    }

    #[test]
    fn memo_summed_bytes_never_exceeds_budget() {
        // Repeated inserts of documents that each fit the budget but whose sum
        // exceeds it: the memo must evict oldest-first, and the summed document
        // bytes must never exceed the budget.
        let mut memo = FrontmatterMemo::new(1024);
        let docs: Vec<String> = (0..100).map(|i| memo_test_document(i, 64)).collect();
        for doc in &docs {
            memo.insert(doc, Some(memo_test_parsed()));
            assert!(
                memo.total_bytes <= memo.budget,
                "summed bytes {} exceeded budget {}",
                memo.total_bytes,
                memo.budget
            );
        }
        // Newest entries stay, oldest are evicted (oldest-first eviction).
        assert!(memo.get(&docs[99]).is_some());
        assert!(memo.get(&docs[98]).is_some());
        assert!(memo.get(&docs[0]).is_none());
        assert!(memo.get(&docs[1]).is_none());
    }

    #[test]
    fn oversized_document_is_not_memoised() {
        // A single document above the budget is never memoised, whatever the memo
        // already holds.
        let budget = 1024;
        let doc = memo_test_document(0, budget + 64);
        assert!(doc.len() > budget);
        let mut memo = FrontmatterMemo::new(budget);
        memo.insert(&doc, Some(memo_test_parsed()));
        assert!(
            memo.get(&doc).is_none(),
            "oversized document must not be memoised"
        );
        assert_eq!(memo.total_bytes, 0);
    }

    #[test]
    fn oversized_document_parses_correctly_on_every_call() {
        // End-to-end: a document larger than the real memo budget is parsed
        // correctly every time (and, per `oversized_document_is_not_memoised`,
        // never memoised — it is simply re-parsed).
        let doc = memo_test_document(0, PARSE_MEMO_BUDGET + 1024);
        assert!(doc.len() > PARSE_MEMO_BUDGET);
        let first = parse_frontmatter(&doc).expect("valid document parses");
        let second = parse_frontmatter(&doc).expect("valid document parses again");
        assert_eq!(
            first.frontmatter.module.as_deref(),
            second.frontmatter.module.as_deref()
        );
        assert_eq!(first.body, second.body);
        assert_eq!(first.errors, second.errors);
        assert_eq!(first.warnings, second.warnings);
        assert_eq!(first.frontmatter.module.as_deref(), Some("memo-test-0"));
        assert_eq!(
            first.body,
            format!("\n# Body\n{}", "x".repeat(PARSE_MEMO_BUDGET + 1024))
        );
    }

    #[test]
    fn small_document_memo_hit_unchanged() {
        // A document within budget is memoised, and a later lookup returns the
        // very stored result — not a re-parse.
        let doc = memo_test_document(0, 64);
        let mut memo = FrontmatterMemo::new(1024);
        memo.insert(&doc, Some(memo_test_parsed()));
        let hit = memo.get(&doc);
        assert!(hit.is_some(), "small document must be memoised");
        assert!(Arc::ptr_eq(
            &hit.unwrap().unwrap(),
            memo.entries[&doc].parsed.as_ref().unwrap()
        ));
    }

    #[test]
    fn malformed_results_still_memoised() {
        // Kept from the old memo: a missing-frontmatter result is stored, so
        // repeated parses of the same malformed document hit the memo.
        let doc = "no frontmatter here at all";
        let mut memo = FrontmatterMemo::new(1024);
        memo.insert(doc, None);
        let hit = memo.get(doc);
        assert!(hit.is_some(), "malformed result must be memoised");
        assert!(hit.unwrap().is_none(), "memoised malformed result is None");
    }

    /// Test invariant: `order` holds exactly one slot per entry, and
    /// `total_bytes` equals the sum of the entries' bytes.
    fn assert_memo_consistent(memo: &FrontmatterMemo) {
        assert_eq!(memo.order.len(), memo.entries.len());
        for key in &memo.order {
            assert!(
                memo.entries.contains_key(key),
                "stale order slot for {}",
                key
            );
        }
        let sum: usize = memo.entries.values().map(|entry| entry.bytes).sum();
        assert_eq!(memo.total_bytes, sum);
    }

    #[test]
    fn duplicate_insert_does_not_double_count() {
        // Two threads can both miss the memo and insert the same content (the
        // get-then-insert in `parse_frontmatter` is not atomic): the second
        // insert must not double-count the bytes or leave a stale order slot.
        let mut memo = FrontmatterMemo::new(1024);
        let doc = "a".repeat(10);
        memo.insert(&doc, Some(memo_test_parsed()));
        memo.insert(&doc, Some(memo_test_parsed()));
        assert_eq!(memo.entries.len(), 1);
        assert_eq!(memo.order.len(), 1);
        assert_eq!(memo.total_bytes, 10);
        assert!(memo.get(&doc).is_some());
    }

    #[test]
    fn duplicate_inserts_and_evictions_keep_accounting_exact() {
        // A mix of duplicate inserts, fresh keys, and evictions must leave the
        // accounting exact at every step. The budget is large enough that
        // duplicates accumulate before any eviction, so double-counting cannot
        // be masked by the eviction loop.
        let mut memo = FrontmatterMemo::new(1000);
        let mut docs: Vec<String> = Vec::new();
        for i in 0..50 {
            if i % 3 == 0 {
                let doc = memo_test_document(i, 20);
                docs.push(doc.clone());
                memo.insert(&doc, Some(memo_test_parsed()));
            } else {
                // Duplicate of an earlier document (it may have been evicted
                // already — inserting it then is a fresh insert, which is fine).
                let doc = docs[i % docs.len()].clone();
                memo.insert(&doc, Some(memo_test_parsed()));
            }
            assert_memo_consistent(&memo);
        }
        assert!(memo.total_bytes <= memo.budget);
    }

    #[test]
    fn parse_frontmatter_small_document_results_still_match() {
        // End-to-end regression guard: repeated parsing of a small document
        // returns equal results.
        let doc = memo_test_document(0, 64);
        let first = parse_frontmatter(&doc).unwrap();
        let second = parse_frontmatter(&doc).unwrap();
        assert_eq!(
            first.frontmatter.module.as_deref(),
            second.frontmatter.module.as_deref()
        );
        assert_eq!(first.body, second.body);
        assert_eq!(first.errors, second.errors);
        assert_eq!(first.warnings, second.warnings);
    }
}
