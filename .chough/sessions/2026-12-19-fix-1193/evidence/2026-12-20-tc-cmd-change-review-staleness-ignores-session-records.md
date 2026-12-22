---
kind: evidence
id: 2026-12-20-tc-cmd-change-review-staleness-ignores-session-records
aliases: []
claim: "Definitive green run for REQ-cmd-change-050, superseding the environment note on 2026-12-19-review-staleness-red-green. Toolchain: the repo pins rust-toolchain.toml channel 1.89.0; raw cargo invocations on this Mac resolve to Homebrew cargo 1.100.1 first, whose new artifact layout has no target/debug/deps, which made the four project_reads/project_writes hygiene scanners fail on a missing directory (pre-existing toolchain incompatibility, unrelated to this change). Under the pinned 1.89.0 toolchain (rustup shim cargo prefixed onto PATH) plus GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=tag.gpgsign GIT_CONFIG_VALUE_0=false (the global gitconfig tag.gpgsign=true makes the changelog fixture plain git tag v0.1 open an editor and deadlock a no-tty suite; pre-existing, unrelated): cargo test --locked = 3383 unit + 1 cmd_change + 830 integration = 4214 passed, 0 failed, 2 ignored. cargo fmt --check exit 0 (rustfmt 1.8.0-stable). fledge run lint (clippy --all-targets -D warnings) exit 0. Bound case argv exit 0. chough cases check exit 0 valid:true. chough change check fix-1193 --no-commit exit 0. specsync change check fix-1193 --commit exit 0 (materialized spec committed 8f0fb694, verification evidence committed 29609c46, consistent with committed tree). Code commit 45b04072. chough change ready fix-1193 exit 1 with 4 findings: 2 pre-existing cross-module case links (spec-sync #1195 subject) and 2 scope-audit artifacts - changelog.d/2026-12-19-review-staleness-ignore-set.md (required by the change docs.md and tasks.md, repo convention declares changelog.d in scope, but the approved affected_paths omits it) and specs/cmd_change/history/fix-1193.md (written by specsync itself as the mandated lifecycle history record). Resolving those two needs Leif's scope extension or a send-back; neither is the worker's to make."
result: passed
evidence_kind: product-test
case: [TC-cmd_change-review-staleness-ignores-session-records]
case_digest: [1aec4133c1edf35524490db86c38a88ad39e7b2b93e0eacd65702fced665aaa4]
revision: 29609c467fab4355178a8fb4bd2217fa171b045c
content: 68be2fed66d087db9fabb1cca45327160def61dd909d42865966b08a4355fd2c
environment: local-macos-arm64
criteria: [SHIP-3.a]
requirements: [REQ-cmd-change-050]
contracts: []
limitations: []
observed: 2026-12-20T02:11:13Z
actor:
  - terminal: t28h
---
**Definitive green run for REQ-cmd-change-050, superseding the environment note on 2026-12-19-review-staleness-red-green. Toolchain: the repo pins rust-toolchain.toml channel 1.89.0; raw cargo invocations on this Mac resolve to Homebrew cargo 1.100.1 first, whose new artifact layout has no target/debug/deps, which made the four project_reads/project_writes hygiene scanners fail on a missing directory (pre-existing toolchain incompatibility, unrelated to this change). Under the pinned 1.89.0 toolchain (rustup shim cargo prefixed onto PATH) plus GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=tag.gpgsign GIT_CONFIG_VALUE_0=false (the global gitconfig tag.gpgsign=true makes the changelog fixture plain git tag v0.1 open an editor and deadlock a no-tty suite; pre-existing, unrelated): cargo test --locked = 3383 unit + 1 cmd_change + 830 integration = 4214 passed, 0 failed, 2 ignored. cargo fmt --check exit 0 (rustfmt 1.8.0-stable). fledge run lint (clippy --all-targets -D warnings) exit 0. Bound case argv exit 0. chough cases check exit 0 valid:true. chough change check fix-1193 --no-commit exit 0. specsync change check fix-1193 --commit exit 0 (materialized spec committed 8f0fb694, verification evidence committed 29609c46, consistent with committed tree). Code commit 45b04072. chough change ready fix-1193 exit 1 with 4 findings: 2 pre-existing cross-module case links (spec-sync #1195 subject) and 2 scope-audit artifacts - changelog.d/2026-12-19-review-staleness-ignore-set.md (required by the change docs.md and tasks.md, repo convention declares changelog.d in scope, but the approved affected_paths omits it) and specs/cmd_change/history/fix-1193.md (written by specsync itself as the mandated lifecycle history record). Resolving those two needs Leif's scope extension or a send-back; neither is the worker's to make.**

Recorded as passed in local-macos-arm64 at revision 29609c467fab, observed 2026-12-20T02:11:13Z.
