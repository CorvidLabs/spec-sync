---
change: fix-1193
artifact: testing
---

# Testing

## Evidence per requirement

| Requirement | Evidence (commit / run) | Result |
|---|---|---|
| REQ-cmd-change-050 | red: `cargo test --locked --test cmd_change` + the three flipped/updated tests failed on unfixed code; green: same runs pass after the fix; full `cargo test --locked` under the pinned 1.89.0 toolchain (with `GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=tag.gpgsign GIT_CONFIG_VALUE_0=false` — the global gitconfig's `tag.gpgsign=true` makes the changelog fixture's plain `git tag v0.1` open an editor and deadlock a no-tty suite; pre-existing, unrelated): 4214 passed, 0 failed, 2 ignored (2026-12-19) | pass |

## Verification commands

- `cargo test --locked`
- `specsync check --strict --require-coverage 100 --force`

## Case-to-requirement binding

The case links a canonical cmd_change requirement while the change is draft;
after scope approval it re-binds to REQ-cmd-change-050 at implementing state.

## Scenarios

1. Review recorded; commit touches only `.chough/sessions/` → ship proceeds (AC1).
2. Same for `.chough/archive/`, `.chough/bugs/` (AC2).
3. Commit touches a product file → review still stales, ship refuses (AC3).
4. `change status` shows the review ignore-set equal to verification's (AC4).
