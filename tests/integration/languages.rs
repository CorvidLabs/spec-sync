use crate::helpers::*;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

// ─── 8. Multi-language ──────────────────────────────────────────────────

#[test]
fn multi_lang_typescript() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_path_buf();

    write_config(&root, "specs", &["src"]);

    fs::create_dir_all(root.join("src/ts-mod")).unwrap();
    fs::write(
        root.join("src/ts-mod/index.ts"),
        "export function greet(name: string): string { return `Hi ${name}`; }\nexport type Greeting = string;\n",
    )
    .unwrap();

    fs::create_dir_all(root.join("specs/ts-mod")).unwrap();
    let spec = valid_spec("ts-mod", &["src/ts-mod/index.ts"]);
    fs::write(root.join("specs/ts-mod/ts-mod.spec.md"), spec).unwrap();

    specsync()
        .arg("check")
        .arg("--root")
        .arg(&root)
        .assert()
        .success()
        .stdout(predicate::str::contains("specs checked"));
}

#[test]
fn multi_lang_rust() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_path_buf();

    write_config(&root, "specs", &["src"]);

    fs::create_dir_all(root.join("src/rs-mod")).unwrap();
    fs::write(
        root.join("src/rs-mod/lib.rs"),
        "pub fn add(a: i32, b: i32) -> i32 { a + b }\npub struct Config { pub name: String }\n",
    )
    .unwrap();

    fs::create_dir_all(root.join("specs/rs-mod")).unwrap();
    let spec = valid_spec("rs-mod", &["src/rs-mod/lib.rs"]);
    fs::write(root.join("specs/rs-mod/rs-mod.spec.md"), spec).unwrap();

    specsync()
        .arg("check")
        .arg("--root")
        .arg(&root)
        .assert()
        .success();
}

#[test]
fn rust_multi_file_pub_crate_exports_pass_strict_in_regex_and_ast_modes() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_path_buf();

    write_config(&root, "specs", &["src"]);
    fs::create_dir_all(root.join("src/rs-mod")).unwrap();
    fs::write(root.join("src/rs-mod/mod.rs"), "pub fn public_root() {}\n").unwrap();
    fs::write(
        root.join("src/rs-mod/worker.rs"),
        "pub(crate) fn run_worker() {}\npub(crate) struct Worker;\npub(crate) const DEFAULT_WORKERS: usize = 1;\n",
    )
    .unwrap();

    fs::create_dir_all(root.join("specs/rs-mod")).unwrap();
    let spec = valid_spec("rs-mod", &["src/rs-mod/mod.rs", "src/rs-mod/worker.rs"])
        .replace(
            "|----------|-----------|---------|-------------|",
            "|----------|-----------|---------|-------------|\n| `public_root` | none | `()` | Public entry point |\n| `run_worker` | none | `()` | Crate worker entry point |\n| `DEFAULT_WORKERS` | none | `usize` | Crate worker default |",
        )
        .replace(
            "|------|-------------|",
            "|------|-------------|\n| `Worker` | Crate-visible worker type |",
        )
        .replace(
            "|-----------|----------|",
            "|-----------|----------|\n| Invalid worker count | Returns an error |",
        )
        .replace(
            "|------|--------|--------|",
            "|------|--------|--------|\n| 2026-07-11 | Test | Document multi-file exports |",
        );
    fs::write(root.join("specs/rs-mod/rs-mod.spec.md"), spec).unwrap();

    for parse_mode in ["regex", "ast"] {
        let config_path = root.join("specsync.json");
        let mut config: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&config_path).unwrap()).unwrap();
        config["parseMode"] = serde_json::Value::String(parse_mode.to_string());
        fs::write(&config_path, serde_json::to_string_pretty(&config).unwrap()).unwrap();

        specsync()
            .args(["check", "--force", "--strict", "--require-coverage", "100"])
            .arg("--root")
            .arg(&root)
            .assert()
            .success()
            .stdout(predicate::str::contains("4/4 exports documented"));
    }
}

#[test]
fn multi_lang_go() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_path_buf();

    write_config(&root, "specs", &["src"]);

    fs::create_dir_all(root.join("src/gomod")).unwrap();
    fs::write(
        root.join("src/gomod/handler.go"),
        "package gomod\n\nfunc HandleRequest() error { return nil }\n\ntype Request struct {\n\tBody string\n}\n",
    )
    .unwrap();

    fs::create_dir_all(root.join("specs/gomod")).unwrap();
    let spec = valid_spec("gomod", &["src/gomod/handler.go"]);
    fs::write(root.join("specs/gomod/gomod.spec.md"), spec).unwrap();

    specsync()
        .arg("check")
        .arg("--root")
        .arg(&root)
        .assert()
        .success();
}

#[test]
fn multi_lang_python() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_path_buf();

    write_config(&root, "specs", &["src"]);

    fs::create_dir_all(root.join("src/pymod")).unwrap();
    fs::write(
        root.join("src/pymod/core.py"),
        "def process_data(data):\n    return data\n\nclass DataProcessor:\n    pass\n",
    )
    .unwrap();

    fs::create_dir_all(root.join("specs/pymod")).unwrap();
    let spec = valid_spec("pymod", &["src/pymod/core.py"]);
    fs::write(root.join("specs/pymod/pymod.spec.md"), spec).unwrap();

    specsync()
        .arg("check")
        .arg("--root")
        .arg(&root)
        .assert()
        .success();
}

#[test]
fn multi_lang_php() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_path_buf();

    write_config(&root, "specs", &["src"]);

    fs::create_dir_all(root.join("src/phpmod")).unwrap();
    fs::write(
        root.join("src/phpmod/Service.php"),
        r#"<?php

namespace App\Auth;

class AuthService {
    public const DEFAULT_TTL = 3600;

    public function validate(string $token): bool {
        return true;
    }

    private function internalCheck(): void {}
}

interface Authenticator {
    public function authenticate(): bool;
}

function standalone_helper(): void {}
"#,
    )
    .unwrap();

    fs::create_dir_all(root.join("specs/phpmod")).unwrap();
    let spec = valid_spec("phpmod", &["src/phpmod/Service.php"]);
    fs::write(root.join("specs/phpmod/phpmod.spec.md"), spec).unwrap();

    specsync()
        .arg("check")
        .arg("--root")
        .arg(&root)
        .assert()
        .success()
        .stdout(predicate::str::contains("specs checked"));
}

#[test]
fn multi_lang_ruby() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_path_buf();

    write_config(&root, "specs", &["src"]);

    fs::create_dir_all(root.join("src/rbmod")).unwrap();
    fs::write(
        root.join("src/rbmod/service.rb"),
        r#"
module Authentication
  class AuthService
    DEFAULT_TTL = 3600

    attr_reader :token

    def validate(token)
      true
    end

    def self.create(config)
      new
    end

    private

    def internal_check
      false
    end
  end
end

def standalone_helper
  true
end
"#,
    )
    .unwrap();

    fs::create_dir_all(root.join("specs/rbmod")).unwrap();
    let spec = valid_spec("rbmod", &["src/rbmod/service.rb"]);
    fs::write(root.join("specs/rbmod/rbmod.spec.md"), spec).unwrap();

    specsync()
        .arg("check")
        .arg("--root")
        .arg(&root)
        .assert()
        .success()
        .stdout(predicate::str::contains("specs checked"));
}

/// A project with one source file whose spec documents exactly `documented`.
fn one_file_project(file: &str, source: &str, documented: &[&str]) -> TempDir {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    write_config(root, "specs", &["src"]);
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join(file), source).unwrap();
    let rows: String = documented
        .iter()
        .map(|name| format!("\n| `{name}` | none | none | Caller-visible behavior |"))
        .collect();
    let spec = valid_spec("player", &[file])
        .replace(
            "|----------|-----------|---------|-------------|",
            &format!("|----------|-----------|---------|-------------|{rows}"),
        )
        .replace(
            "|-----------|----------|",
            "|-----------|----------|\n| Invalid input | Returns an error |",
        )
        .replace(
            "|------|--------|--------|",
            "|------|--------|--------|\n| 2026-12-22 | Test | Document the script |",
        );
    fs::create_dir_all(root.join("specs/player")).unwrap();
    fs::write(root.join("specs/player/player.spec.md"), spec).unwrap();
    tmp
}

const GDSCRIPT_PLAYER: &str = "extends Node\n\nsignal died\n@export var hp := 3\n\nfunc _ready():\n\tpass\n\nfunc jump(\n\theight: float,\n) -> void:\n\tpass\n";

// REQ-exports-012
#[test]
fn gdscript_documented_symbols_pass_strict() {
    let tmp = one_file_project("src/player.gd", GDSCRIPT_PLAYER, &["died", "hp", "jump"]);
    specsync()
        .args(["check", "--force", "--strict", "--require-coverage", "100"])
        .arg("--root")
        .arg(tmp.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("3/3 exports documented"))
        .stdout(predicate::str::contains("File coverage: 1/1"));
}

// REQ-exports-012
#[test]
fn gdscript_undocumented_function_fails_strict() {
    let tmp = one_file_project("src/player.gd", GDSCRIPT_PLAYER, &["died", "hp"]);
    specsync()
        .args(["check", "--force", "--strict"])
        .arg("--root")
        .arg(tmp.path())
        .assert()
        .failure()
        .stdout(predicate::str::contains(
            "Undocumented export 'jump' from src/player.gd",
        ))
        .stdout(predicate::str::contains("_ready").not());
}

// REQ-exports-012
#[test]
fn gdscript_documented_function_that_no_longer_exists_fails() {
    let tmp = one_file_project(
        "src/player.gd",
        GDSCRIPT_PLAYER,
        &["died", "hp", "jump", "crouch"],
    );
    specsync()
        .args(["check", "--force"])
        .arg("--root")
        .arg(tmp.path())
        .assert()
        .failure()
        .stdout(predicate::str::contains(
            "Spec documents 'crouch' but no matching export found in source",
        ));
}

const CORVID_LOG: &str = "pub effect Log {\n    fn write(_ m: StrView)\n}\n\nfn helper() { }\n\npub fn info(_ m: StrView) needs Log {\n    Log.write(\"{m} \\{ pub fn no() \")\n}\n";

// REQ-exports-013
#[test]
fn corvid_documented_symbols_pass_strict() {
    let tmp = one_file_project("src/log.cv", CORVID_LOG, &["Log", "info"]);
    specsync()
        .args(["check", "--force", "--strict", "--require-coverage", "100"])
        .arg("--root")
        .arg(tmp.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("2/2 exports documented"))
        .stdout(predicate::str::contains("File coverage: 1/1"));
}

// REQ-exports-013
#[test]
fn corvid_undocumented_and_missing_functions_fail() {
    let undocumented = one_file_project("src/log.cv", CORVID_LOG, &["Log"]);
    specsync()
        .args(["check", "--force", "--strict"])
        .arg("--root")
        .arg(undocumented.path())
        .assert()
        .failure()
        .stdout(predicate::str::contains(
            "Undocumented export 'info' from src/log.cv",
        ))
        .stdout(predicate::str::contains("helper").not());
    let gone = one_file_project("src/log.cv", CORVID_LOG, &["Log", "info", "trace"]);
    specsync()
        .args(["check", "--force"])
        .arg("--root")
        .arg(gone.path())
        .assert()
        .failure()
        .stdout(predicate::str::contains("trace"));
}

// ─── Batch Operations ────────────────────────────────────────────────────

#[test]
fn score_all_format_table_outputs_headers() {
    let tmp = TempDir::new().unwrap();
    let root = setup_minimal_project(&tmp);

    specsync()
        .args(["score", "--all", "--format", "table", "--root"])
        .arg(&root)
        .assert()
        .success()
        .stdout(predicate::str::contains("Spec"))
        .stdout(predicate::str::contains("Score"))
        .stdout(predicate::str::contains("Grade"));
}

#[test]
fn score_all_format_csv_outputs_header_row() {
    let tmp = TempDir::new().unwrap();
    let root = setup_minimal_project(&tmp);

    specsync()
        .args(["score", "--all", "--format", "csv", "--root"])
        .arg(&root)
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "spec,score,grade,frontmatter,sections,api,depth,freshness",
        ));
}

#[test]
fn score_all_format_csv_includes_summary_row() {
    let tmp = TempDir::new().unwrap();
    let root = setup_minimal_project(&tmp);

    specsync()
        .args(["score", "--all", "--format", "csv", "--root"])
        .arg(&root)
        .assert()
        .success()
        .stdout(predicate::str::contains("SUMMARY,"));
}

#[test]
fn score_format_table_without_all_flag_still_works() {
    let tmp = TempDir::new().unwrap();
    let root = setup_minimal_project(&tmp);

    // --all is optional; table output should work without it
    specsync()
        .args(["score", "--format", "table", "--root"])
        .arg(&root)
        .assert()
        .success()
        .stdout(predicate::str::contains("Grade"));
}

#[test]
fn generate_uncovered_flag_accepted() {
    let tmp = TempDir::new().unwrap();
    let root = setup_minimal_project(&tmp);

    // --uncovered is a no-op when all modules are specced
    specsync()
        .args(["generate", "--uncovered", "--root"])
        .arg(&root)
        .assert()
        .success();
}

#[test]
fn generate_batch_empty_list_skips_gracefully() {
    let tmp = TempDir::new().unwrap();
    let root = setup_minimal_project(&tmp);

    // Request a module that doesn't exist in coverage
    specsync()
        .args(["generate", "--batch", "nonexistent-module", "--root"])
        .arg(&root)
        .assert()
        .success()
        .stdout(
            predicate::str::contains("not found in coverage report")
                .or(predicate::str::contains("Nothing to generate")),
        );
}

#[test]
fn import_without_args_or_flags_shows_error() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_path_buf();
    write_config(&root, "specs", &["src"]);

    specsync()
        .args(["import", "--root"])
        .arg(&root)
        .assert()
        .failure()
        .stderr(
            predicate::str::contains("SOURCE is required").or(predicate::str::contains("required")),
        );
}

#[test]
fn import_from_dir_imports_markdown_files() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_path_buf();
    write_config(&root, "specs", &["src"]);
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::create_dir_all(root.join("specs")).unwrap();
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/widget.rs"), "pub fn widget() {}\n").unwrap();

    fs::write(
        root.join("docs/widget.spec.md"),
        "---\nmodule: widget\nversion: 3\nstatus: draft\nfiles:\n  - src/widget.rs\n---\n\n# Widget Spec\n\n## Purpose\n\nThis is the original purpose text that must survive import.\n",
    )
    .unwrap();

    specsync()
        .args(["import", "--from-dir", "docs", "--root"])
        .arg(&root)
        .assert()
        .success()
        .stdout(predicate::str::contains("1 imported"));

    let imported = fs::read_to_string(root.join("specs/widget/widget.spec.md")).unwrap();
    assert!(imported.contains("module: widget"));
    assert!(imported.contains("version: 3"));
    assert!(imported.contains("  - src/widget.rs"));
    assert!(imported.contains("This is the original purpose text that must survive import."));
    assert!(!imported.contains("Confluence"));
    assert!(imported.contains("Imported from local directory"));

    // A frontmatter-complete import has no frontmatter failure under check.
    specsync()
        .arg("check")
        .arg("--root")
        .arg(&root)
        .assert()
        .success()
        .stdout(predicate::str::contains("Frontmatter missing").not());
}

#[test]
fn import_from_dir_preserves_existing_sections() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_path_buf();
    write_config(&root, "specs", &["src"]);
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/widget.rs"), "pub fn widget() {}\n").unwrap();

    fs::write(
        root.join("docs/widget.md"),
        "---\nmodule: widget\nfiles:\n  - src/widget.rs\n---\n\n# Widget\n\n## Purpose\n\nWidget purpose.\n\n## Invariants\n\n1. Widgets are immutable.\n\n## Change Log\n\n| Date | Change |\n|------|--------|\n| 2026-01-01 | Hand-written entry |\n",
    )
    .unwrap();

    specsync()
        .args(["import", "--from-dir", "docs", "--root"])
        .arg(&root)
        .assert()
        .success();

    let imported = fs::read_to_string(root.join("specs/widget/widget.spec.md")).unwrap();
    assert!(imported.contains("1. Widgets are immutable."));
    // The hand-written Change Log row survives and the import row is appended.
    assert!(imported.contains("Hand-written entry"));
    assert!(imported.contains("Imported from local directory"));
    // Missing sections are still scaffolded.
    assert!(imported.contains("## Public API"));
    assert!(imported.contains("## Error Cases"));
}

#[test]
fn import_from_dir_warns_for_doc_without_files() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_path_buf();
    write_config(&root, "specs", &["src"]);
    fs::create_dir_all(root.join("docs")).unwrap();

    fs::write(
        root.join("docs/design.md"),
        "# Design Doc\n\nSome prose about the design.\n",
    )
    .unwrap();

    // A parseable doc imports as a draft with a loud empty-files warning (HI SETUP-5).
    specsync()
        .args(["import", "--from-dir", "docs", "--root"])
        .arg(&root)
        .assert()
        .success()
        .stdout(predicate::str::contains("1 imported"))
        .stdout(predicate::str::contains("empty `files:` list"));

    let imported = fs::read_to_string(root.join("specs/design/design.spec.md")).unwrap();
    assert!(imported.contains("status: draft"));
    assert!(imported.contains("Some prose about the design."));
}

#[test]
fn import_from_dir_skips_existing_specs() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_path_buf();
    write_config(&root, "specs", &["src"]);
    fs::create_dir_all(root.join("docs")).unwrap();

    // Pre-create the spec
    let spec_dir = root.join("specs/my-feature");
    fs::create_dir_all(&spec_dir).unwrap();
    fs::write(
        spec_dir.join("my-feature.spec.md"),
        valid_spec("my-feature", &[]),
    )
    .unwrap();

    // Write the same-named doc
    fs::write(
        root.join("docs/my-feature.md"),
        "---\nmodule: my-feature\nfiles:\n  - src/main.rs\n---\n\n# My Feature\n\nAlready exists.\n",
    )
    .unwrap();

    specsync()
        .args(["import", "--from-dir", "docs", "--root"])
        .arg(&root)
        .assert()
        .success()
        .stdout(predicate::str::contains("skipped"));
}

#[test]
fn import_from_dir_nonexistent_directory_errors() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_path_buf();
    write_config(&root, "specs", &["src"]);
    fs::create_dir_all(root.join("specs")).unwrap();

    specsync()
        .args(["import", "--from-dir", "nonexistent-dir", "--root"])
        .arg(&root)
        .assert()
        .failure()
        .stderr(
            predicate::str::contains("Directory not found")
                .or(predicate::str::contains("not found")),
        );
}
