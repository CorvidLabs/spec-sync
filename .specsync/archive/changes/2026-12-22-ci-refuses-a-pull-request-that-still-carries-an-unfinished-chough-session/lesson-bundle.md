# Lesson bundle: ci-refuses-a-pull-request-that-still-carries-an-unfinished-chough-session

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: CI refuses a pull request that still carries an unfinished Chough session
- **Kind**: Operations
- **Paths**: .github/workflows/ci.yml, AGENTS.md, INTENT.md, docs/ci-confidence.md, fledge.toml, hi/ci.md, .github/scripts/chough-sessions.sh, .github/scripts/test-chough-sessions.sh, changelog.d/2026-12-22-no-open-chough-sessions.md
- **Acceptance**: Archive fails on a tip that tracks any file inside a folder under .chough/sessions/, and names each session and the command that finishes it.
- **Acceptance**: Archive passes when no such folder is tracked.
- **Acceptance**: The check fails when Git cannot list the files.
- **Acceptance**: An open SpecSync change is still reported in the same run.

## Evidence

- Verification commit: `d29d5a7d3b6a669108e56d7b2fb8033b6f95ada4`
- Base commit: `7f01c3c8c9d3015e7676421adc86ea6c75ce245d`
- Verified by: `specsync check (no spec in scope)`

## From the change's context.md

# Context

Eighteen finished Chough sessions had merged to main because nothing checked for them (#1209 removes them). CI-12 is the wish in one sentence, confirmed by Leif on 2026-12-22.

## From the change's design.md

# Design

The script reads the Git index, not the disk, because only tracked files merge. It fails when Git fails.

## From the change's testing.md

# Testing

- `test-chough-sessions.sh`: no Chough, archived story only, untracked session, tracked session, leftover evidence, two sessions, and a folder that is not a repository.
- On main before #1209, the script fails and names all 18 sessions.
- `test-required-ci-gate.py`, `test-ci-trigger-paths.py` and `test-classify-ci-paths.sh` pass.

## Where these lessons go

This change declared no affected specs, so there is no module context to fold into.
