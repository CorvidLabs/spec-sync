## MODIFIED

### REQUIREMENT REQ-cmd-change-051

The archive-readiness warning distinguishes carried archives from no change ever present. On a pull request whose diff adds files under `.specsync/archive/` — a change the PR demonstrably carried and shipped — the zero-workspace warning SHALL NOT advise adding a change; it SHALL instead name the carried archive (for example `A SpecSync change was carried and archived by this pull request (.specsync/archive/...) — nothing to add.`) and still exit 0. Only a PR that changes product code with no change package ever present — no archive additions and no active workspace — receives the existing `No SpecSync change workspace on this pull request. If it changes product code, consider whether it needs a change; docs and CI-only pull requests are fine.` advice. The shell sentence in `.github/scripts/archive-readiness.sh` and `pull_request_archive_sentence` in `src/commands/change.rs` SHALL stay word for word in step (#1184's constraint), including the new archive-carrying sentence. The distinction is a text-mode sentence: `--json` carries the structured fields (`archive_carried`, workspace state, blockers) from which the distinction is derivable, not the sentence itself.

#### Acceptance Criteria

- A PR diff that adds `.specsync/archive/...` files with no active workspace gets the carried-archive sentence, never the add-a-change advice, and the gate still exits 0.
- A product-code PR with no archive additions and no workspace still gets the existing zero-workspace advice, exit 0 unchanged.
- The shell and Rust sentences match word for word for both the zero and carried-archive cases.
- The distinction is a text-mode sentence; `--json` carries the structured fields (`archive_carried`, workspace state, blockers) and not the sentence itself.
