use regex::Regex;
use std::sync::LazyLock;

/// A top-level declaration that other packages may use. Everything without `pub`
/// is private to its package.
static CORVID_DECL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bpub\s+(?:fn|struct|enum|effect)\s+([A-Za-z_]\w*)").unwrap());

/// Strings may hold expressions, which may hold strings. The language allows 64
/// levels; anything deeper is not Corvid and is skipped as plain text.
const MAX_STRING_DEPTH: usize = 64;

/// Extract public symbols from Corvid source code.
///
/// Only the top level counts: `pub fn`, `pub struct`, `pub enum` and `pub effect`.
/// `pub` fields and methods, variants and effect ops are not reported, because a
/// flat symbol list cannot say which type a member is on.
pub fn extract_exports(content: &str) -> Vec<String> {
    let mut symbols: Vec<String> = Vec::new();
    for caps in CORVID_DECL.captures_iter(&strip_non_code(content)) {
        if !symbols.iter().any(|s| s == &caps[1]) {
            symbols.push(caps[1].to_string());
        }
    }
    symbols
}

/// Replace comments, literals and everything inside braces with spaces, so only
/// the headers of top-level declarations are left.
///
/// This is a scan rather than a regex because block comments nest, a brace may sit
/// inside a string or a byte literal, and a string may contain code.
pub(super) fn strip_non_code(content: &str) -> String {
    let bytes = content.as_bytes();
    let mut output = String::with_capacity(content.len());
    let mut depth = 0_usize;
    let mut index = 0;

    while index < bytes.len() {
        if let Some(end) = skip_non_code(bytes, index, 0) {
            output.push(' ');
            index = end;
            continue;
        }
        let width = content[index..].chars().next().map_or(1, char::len_utf8);
        match bytes[index] {
            b'{' => depth += 1,
            b'}' => {
                depth = depth.saturating_sub(1);
                output.push(' ');
            }
            _ if depth == 0 => output.push_str(&content[index..index + width]),
            _ => {}
        }
        index += width;
    }

    output
}

/// The index just past the comment or literal that starts at `start`, if one does.
fn skip_non_code(bytes: &[u8], start: usize, level: usize) -> Option<usize> {
    let rest = &bytes[start..];
    if rest.starts_with(b"//") {
        let line = rest.iter().position(|&b| b == b'\n');
        return Some(line.map_or(bytes.len(), |n| start + n));
    }
    if rest.starts_with(b"/*") {
        return Some(comment_end(bytes, start));
    }
    match rest.first()? {
        b'"' => Some(string_end(bytes, start, level)),
        // `'a'` or `'\n'`. Anything else is not a byte literal; skip only the quote.
        b'\'' => match rest {
            [_, b'\\', _, b'\'', ..] => Some(start + 4),
            [_, _, b'\'', ..] => Some(start + 3),
            _ => Some(start + 1),
        },
        _ => None,
    }
}

/// The index just past the block comment that opens at `start`. They nest.
fn comment_end(bytes: &[u8], start: usize) -> usize {
    let mut depth = 0_usize;
    let mut index = start;
    while index < bytes.len() {
        if bytes[index..].starts_with(b"/*") {
            depth += 1;
            index += 2;
        } else if bytes[index..].starts_with(b"*/") {
            depth -= 1;
            index += 2;
            if depth == 0 {
                return index;
            }
        } else {
            index += 1;
        }
    }
    bytes.len()
}

/// The index just past the string that opens at `start`. A string ends at its
/// line, so an unfinished one hides nothing after it.
fn string_end(bytes: &[u8], start: usize, level: usize) -> usize {
    let mut index = start + 1;
    // Braces open in the `{expr}` being read; 0 in the text of the string.
    let mut braces = 0_usize;
    while index < bytes.len() && bytes[index] != b'\n' {
        if braces > 0
            && level < MAX_STRING_DEPTH
            && let Some(end) = skip_non_code(bytes, index, level + 1)
        {
            index = end;
            continue;
        }
        match bytes[index] {
            b'\\' if braces == 0 && bytes.get(index + 1).is_some_and(|&b| b != b'\n') => index += 1,
            b'"' if braces == 0 => return index + 1,
            b'{' => braces += 1,
            b'}' => braces = braces.saturating_sub(1),
            _ => {}
        }
        index += 1;
    }
    index
}

#[cfg(test)]
mod tests {
    use super::extract_exports;

    #[test]
    fn test_corvid_every_public_declaration_kind() {
        let src = r#"
import Text

/// Where entries go.
pub effect Log {
    fn write(_ entry: Entry)
}
pub enum Level { Info, Error(String) }
pub struct Entry {
    pub level: Level
    message: String
    pub fn is_error(self) -> Bool { true }
    pub fn new() -> Entry { Entry { level: Level.Info, message: "" } }
}
pub fn info(_ message: StrView, with move metadata: Map<String, String> = {}) needs Log {
    Log.write(Entry.new())
}
pub fn twice(_ n: Int) -> Int { n * 2 } pub fn next(_ n: Int) -> Int { n + 1 }
pub
fn split_over_lines() { }
"#;
        assert_eq!(
            extract_exports(src),
            [
                "Log",
                "Level",
                "Entry",
                "info",
                "twice",
                "next",
                "split_over_lines"
            ]
        );
    }

    #[test]
    fn test_corvid_private_names_are_not_reported() {
        let src = "fn helper() { }\nstruct Inner { pub x: Int }\nenum Kind { A }\neffect Ask { fn ask() }\nfn main() needs Console { }\ntest \"pub fn a\" { }\nprop \"p\" (n: Int) { }\n";
        assert!(extract_exports(src).is_empty());
    }

    #[test]
    fn test_corvid_comments_and_literals_are_ignored() {
        let src = r#"// pub fn a() { }
/* pub fn b() /* pub fn c() */ pub fn d() */
pub fn e() -> StrView { "} pub fn f() \{ \" } // " }
pub fn g() -> Byte { '}' }
pub fn h() -> Byte { '"' }
pub fn i() -> Byte { '\'' }
pub fn j(_ s: StrView = "pub fn k()") { }
pub fn l() { }
"#;
        assert_eq!(extract_exports(src), ["e", "g", "h", "i", "j", "l"]);
    }

    #[test]
    fn test_corvid_strings_hold_expressions() {
        let src = r#"pub fn a() -> String { "x {f("}")} {if b { "{c}" } else { "\{" }} {'"'} {'}'} {1 /* " } */}" }
pub fn d() { }
"#;
        assert_eq!(extract_exports(src), ["a", "d"]);
    }

    #[test]
    fn test_corvid_code_after_an_unmatched_quote_is_still_read() {
        assert_eq!(extract_exports("fn f() { 'x } pub fn g() { }"), ["g"]);
    }

    #[test]
    fn test_corvid_unfinished_source() {
        for src in [
            "pub fn a() { \"open",
            "pub fn a() { \"open {",
            "pub fn a() { \"\\",
            "pub fn a() { '",
            "pub fn a() { '\\",
            "pub fn a() /* open",
            "pub fn a() }",
        ] {
            assert_eq!(extract_exports(src), ["a"], "{src:?}");
        }
        assert_eq!(
            extract_exports("pub fn a() { \"open }\n}\r\npub fn é() { }\npub fn b() { }"),
            ["a", "b"]
        );
        // Deeper than the language allows: no crash.
        extract_exports(&"\"{".repeat(100_000));
    }
}
