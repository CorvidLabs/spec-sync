use regex::Regex;
use std::sync::LazyLock;

/// A public top-level GDScript declaration, matched against one statement of
/// blanked source. Leading annotations (`@export`, `@export_range(...)`,
/// `@abstract`) and `static` are skipped; [`strip_non_code`] has already emptied
/// annotation arguments and joined any that span lines. A name starting with an
/// underscore is private by convention (`_ready`, `_helper`) and does not match.
static GDSCRIPT_DECL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:@\w+\s*(?:\(\s*\)\s*)?)*(?:static\s+)?(class_name|class|signal|func|enum|const|var)\s+([^\W\d_]\w*)",
    )
    .unwrap()
});

/// Extract public symbols from GDScript source code.
///
/// Only the script's own top level counts: anything indented is a local, a
/// property accessor or a member of an inner class. Inner classes are reported by
/// name alone, because a flat symbol list cannot say which class a member is on.
pub fn extract_exports(content: &str) -> Vec<String> {
    let stripped = strip_non_code(content);
    let mut symbols: Vec<String> = Vec::new();

    for line in stripped.lines() {
        if line.starts_with(char::is_whitespace) {
            continue;
        }
        for statement in line.split(';') {
            let statement = statement.trim_start();
            if let Some(caps) = GDSCRIPT_DECL.captures(statement) {
                let name = caps[2].to_string();
                if !symbols.contains(&name) {
                    symbols.push(name);
                }
            }
            // `func f(): a(); var b` is one line, but `b` belongs to the body.
            // A header with no colon is an abstract function, which has no body.
            if opens_block(statement) {
                break;
            }
        }
    }

    symbols
}

/// Whether a statement is a function or class header whose body starts on the
/// same line, public or not.
fn opens_block(statement: &str) -> bool {
    static BLOCK_HEADER: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:@\w+\s*(?:\(\s*\)\s*)?)*(?:static\s+)?(?:func|class)\s[^:]*:").unwrap()
    });
    BLOCK_HEADER.is_match(statement)
}

/// Replace comments, string contents and everything inside brackets with spaces,
/// and join lines continued by an open bracket or a trailing backslash, so each
/// remaining line starts one statement.
///
/// This is a scan rather than a regex because `#` may sit inside a string and a
/// quote inside a comment. A backslash also hides the next character in an
/// `r"..."` string, so raw strings need no separate case.
pub(super) fn strip_non_code(content: &str) -> String {
    let content = content.strip_prefix('\u{feff}').unwrap_or(content);
    let bytes = content.as_bytes();
    let mut output = String::with_capacity(content.len());
    let mut depth = 0_usize;
    let mut index = 0;

    while index < bytes.len() {
        match bytes[index] {
            b'#' => {
                while index < bytes.len() && bytes[index] != b'\n' {
                    index += 1;
                }
                continue;
            }
            quote @ (b'"' | b'\'') => {
                index = string_end(bytes, index, quote);
                output.push(' ');
                continue;
            }
            b'(' | b'[' | b'{' => {
                if depth == 0 {
                    output.push(bytes[index] as char);
                }
                depth += 1;
            }
            b')' | b']' | b'}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    output.push(bytes[index] as char);
                }
            }
            b'\\' if depth == 0 => {
                output.push(' ');
                if bytes[index + 1..].starts_with(b"\r\n") {
                    index += 2;
                } else if bytes[index + 1..].starts_with(b"\n") {
                    index += 1;
                }
            }
            _ => {
                let width = content[index..].chars().next().map_or(1, char::len_utf8);
                if depth == 0 {
                    output.push_str(&content[index..index + width]);
                }
                index += width;
                continue;
            }
        }
        index += 1;
    }

    output
}

/// The index just past the string literal that opens at `start`.
fn string_end(bytes: &[u8], start: usize, quote: u8) -> usize {
    let triple = [quote; 3];
    let delimiter: &[u8] = if bytes[start..].starts_with(&triple) {
        &triple
    } else {
        &triple[..1]
    };
    let mut index = start + delimiter.len();
    while index < bytes.len() {
        if bytes[index] == b'\\' {
            index += 2;
        } else if bytes[index..].starts_with(delimiter) {
            return index + delimiter.len();
        } else {
            index += 1;
        }
    }
    bytes.len()
}

#[cfg(test)]
mod tests {
    use super::extract_exports;

    #[test]
    fn test_gdscript_every_declaration_kind() {
        let src = r#"
class_name Player extends CharacterBody2D
signal died
signal hit(amount: int)
enum State { IDLE, RUN }
const MAX_HP := 10
var hp = MAX_HP
static var count: int = 0
func jump() -> void:
	pass
static func make(name: String) -> Player:
	return null
"#;
        assert_eq!(
            extract_exports(src),
            [
                "Player", "died", "hit", "State", "MAX_HP", "hp", "count", "jump", "make"
            ]
        );
    }

    #[test]
    fn test_gdscript_script_without_class_name() {
        let src = "extends Node\n\nfunc start():\n\tpass\n";
        assert_eq!(extract_exports(src), ["start"]);
        assert!(extract_exports("extends Node\n").is_empty());
        assert!(extract_exports("").is_empty());
    }

    #[test]
    fn test_gdscript_underscore_names_are_private() {
        let src = "var _hp = 1\n@export var _seen = 1\nconst _A = 1\nsignal _s\nenum _E { X }\nclass _C:\n\tpass\nfunc _ready():\n\tpass\nstatic func _help():\n\tpass\nvar a_b = 1\n";
        assert_eq!(extract_exports(src), ["a_b"]);
    }

    #[test]
    fn test_gdscript_annotations_same_line_and_above() {
        let src = r#"@tool
@icon("res://art/a(b).png")
class_name Card
@export var title: String
@export_range(0, 10, 0.5) var speed := 1.0
@export_enum("A)", "B") var kind: int
@export_range(0, (1 + 2)) var nested = 1
@onready var label: Label = $"UI/Label#1"
@export
var above: int
@export_group("Look")
@export_multiline @warning_ignore("x") var stacked = ""
@export_enum(
	"One", # first (of two
	"Two",
) var spread: String
@rpc("any_peer")
func sync_state():
	pass
@abstract func draw()
"#;
        assert_eq!(
            extract_exports(src),
            [
                "Card",
                "title",
                "speed",
                "kind",
                "nested",
                "label",
                "above",
                "stacked",
                "spread",
                "sync_state",
                "draw"
            ]
        );
    }

    #[test]
    fn test_gdscript_typed_untyped_and_multi_line_signatures() {
        let src = "func untyped(a, b = 2):\n\tpass\nfunc typed(a: Array[int], b := {}) -> Dictionary[String, int]:\n\treturn {}\nfunc wide(\n\ta: int,\nvar_like = 1,\n) -> void:\n\tpass\nfunc \\\n\tcontinued():\n\tpass\nconst TABLE = {\n\"k\": 1,\n}\nvar last\n";
        assert_eq!(
            extract_exports(src),
            ["untyped", "typed", "wide", "continued", "TABLE", "last"]
        );
    }

    #[test]
    fn test_gdscript_comments_are_ignored() {
        let src = "# func a():\n## var b\nvar c = 1 # var d; func e()\n# it's \"unbalanced\nvar f = \"#\" # tail\nvar g\n";
        assert_eq!(extract_exports(src), ["c", "f", "g"]);
    }

    #[test]
    fn test_gdscript_declarations_inside_strings_are_ignored() {
        let src = r#"const A = """
func fake_one():
var it's = "x"
"""
const B = '''
func fake_two():
'''
const C = "one \" two
func fake_three():
"
const D = r"\d\""
const E = 'say "hi" # no'
var after = &"name"
"#;
        assert_eq!(extract_exports(src), ["A", "B", "C", "D", "E", "after"]);
    }

    #[test]
    fn test_gdscript_inner_class_by_name_only() {
        let src = "class Snapshot extends RefCounted:\n\tvar hp := 1\n\tsignal gone\n\tfunc start():\n\t\tpass\n\tclass Deep:\n\t\tpass\nclass Other:\n\tfunc start():\n\t\tpass\nfunc after():\n\tpass\n";
        assert_eq!(extract_exports(src), ["Snapshot", "Other", "after"]);
    }

    #[test]
    fn test_gdscript_enum_values_are_not_reported() {
        let src = "enum { LOOSE, ENDS }\nenum Kind {\n\tONE,\nTWO,\n}\n";
        assert_eq!(extract_exports(src), ["Kind"]);
    }

    #[test]
    fn test_gdscript_locals_and_accessors_are_not_reported() {
        let src = "var hp: int = 1:\n\tset(value):\n\t\tvar clamped = value\n\t\thp = clamped\n\tget:\n\t\treturn hp\nfunc go():\n\tconst LIMIT = 1\n\tvar f = func(x): return x\n";
        assert_eq!(extract_exports(src), ["hp", "go"]);
    }

    #[test]
    fn test_gdscript_semicolons_and_one_line_bodies() {
        let src = "var a = 1; var b = 2\nfunc f(): var local = 1; var also_local = 2\nfunc _g(): var hidden = 1; var also_hidden = 2\n@abstract func h(); var c\n";
        assert_eq!(extract_exports(src), ["a", "b", "f", "h", "c"]);
    }

    #[test]
    fn test_gdscript_encoding_and_unfinished_source() {
        assert_eq!(
            extract_exports(
                "\u{feff}class_name A\r\nvar é_x = 'ü'\r\nfunc b( \\\r\n):\r\n\tpass\r\n"
            ),
            ["A", "é_x", "b"]
        );
        for src in [
            "var a = \"open",
            "var a = '\\",
            "var a \\",
            "var a = (",
            "var a = )",
        ] {
            assert_eq!(extract_exports(src), ["a"], "{src:?}");
        }
    }
}
