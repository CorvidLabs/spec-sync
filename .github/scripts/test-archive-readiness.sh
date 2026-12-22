#!/usr/bin/env bash
# The Archive check's three answers: one open change, several, and no change
# workspace at all, and never `ship` for a copy the remote default already
# archived (#902). No workspace is reported distinctly from "all changes are
# archived" (#1184).
set -euo pipefail

script="$(cd "$(dirname "$0")" && pwd)/archive-readiness.sh"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

write_change() {
    local id="$1" state="$2" ship="$3"
    local dir="$tmp/.specsync/changes/$id"
    mkdir -p "$dir"
    if [[ "$ship" == "yes" ]]; then
        printf '{"state":"%s","workflow_version":2}\n' "$state" >"$dir/state.json"
        printf '{"verdict":"pass","implementation_commit":"%s"}\n' "$head" >"$dir/review.json"
        printf '{}\n' >"$dir/verification.json"
    else
        printf '{"state":"%s"}\n' "$state" >"$dir/state.json"
    fi
}

assert_fail() {
    local expected="$1"
    shift
    local output status
    set +e
    output="$("$script" "$tmp" 2>&1)"
    status=$?
    set -e
    [[ "$status" -ne 0 ]] || { echo "expected failure, got: $output" >&2; exit 1; }
    [[ "$output" == "$expected" ]] || { echo "got: $output" >&2; echo "want: $expected" >&2; exit 1; }
}

assert_pass() {
    local output status
    set +e
    output="$("$script" "$tmp" 2>&1)"
    status=$?
    set -e
    [[ "$status" -eq 0 ]] || { echo "expected success, got ($status): $output" >&2; exit 1; }
    # #1184: a pull request with no change workspace at all is reported with its
    # own sentence, never the all-archived sentence that reads as if changes
    # existed and were archived.
    [[ "$output" == "No SpecSync change workspace on this pull request. If it changes product code, consider whether it needs a change; docs and CI-only pull requests are fine." ]] || {
        echo "got: $output" >&2
        exit 1
    }
    [[ "$output" != "All changes are archived."* ]] || {
        echo "zero-workspace pull request got the all-archived sentence (#1184): $output" >&2
        exit 1
    }
}

git -C "$tmp" init -b main >/dev/null
git -C "$tmp" config user.email archive@specsync.dev
git -C "$tmp" config user.name "Archive check"
printf 'seed\n' >"$tmp/README.md"
git -C "$tmp" add README.md
git -C "$tmp" commit -m "seed" >/dev/null
head="$(git -C "$tmp" rev-parse HEAD)"

write_change draft-notes draft no
assert_fail "This pull request is not finished. \`draft-notes\` is still open. Run \`specsync change status draft-notes\`."

write_change zebra-feature verifying yes
assert_fail "This pull request is not finished. Archive \`zebra-feature\` first. Still open: \`zebra-feature\`, \`draft-notes\`. Run \`specsync change ship zebra-feature\`."

# A blocking review must not be told to ship.
printf '{"verdict":"block","implementation_commit":"%s"}\n' "$head" >"$tmp/.specsync/changes/zebra-feature/review.json"
assert_fail "This pull request is not finished. Archive \`zebra-feature\` first. Still open: \`zebra-feature\`, \`draft-notes\`. Run \`specsync change status zebra-feature\`."

# Accepted is closer to the archive than a verifying change.
printf '{"verdict":"pass","implementation_commit":"%s"}\n' "$head" >"$tmp/.specsync/changes/zebra-feature/review.json"
write_change almost-done accepted no
assert_fail "This pull request is not finished. Archive \`almost-done\` first. Still open: \`almost-done\`, \`zebra-feature\`, \`draft-notes\`. Run \`specsync change status almost-done\`."

# A state that says archived, left in the active tree, is still open.
rm -rf "$tmp/.specsync"
mkdir -p "$tmp/.specsync/changes/left-behind"
printf '{"state":"archived"}\n' >"$tmp/.specsync/changes/left-behind/state.json"
assert_fail "This pull request is not finished. \`left-behind\` is still open. Run \`specsync change status left-behind\`."

# A directory that holds a file but no state.json is damaged and still open.
# An empty deltas/ sibling is a husk and must not appear in the sentence.
rm -rf "$tmp/.specsync"
mkdir -p "$tmp/.specsync/changes/broken-notes"
printf '# context\n' >"$tmp/.specsync/changes/broken-notes/context.md"
mkdir -p "$tmp/.specsync/changes/left-husk/deltas"
assert_fail "This pull request is not finished. \`broken-notes\` is still open. Run \`specsync change status broken-notes\`."

# A regular file nested under deltas/ is the same damage, not a husk.
rm -rf "$tmp/.specsync"
mkdir -p "$tmp/.specsync/changes/nested-damage/deltas"
printf 'note\n' >"$tmp/.specsync/changes/nested-damage/deltas/note.md"
assert_fail "This pull request is not finished. \`nested-damage\` is still open. Run \`specsync change status nested-damage\`."

# A symlink is a file Git can track, so it is not a husk.
rm -rf "$tmp/.specsync"
mkdir -p "$tmp/.specsync/changes/linked-notes"
ln -s missing-target "$tmp/.specsync/changes/linked-notes/pointer"
assert_fail "This pull request is not finished. \`linked-notes\` is still open. Run \`specsync change status linked-notes\`."

# An empty deltas/ husk is not an open change.
rm -rf "$tmp/.specsync"
mkdir -p "$tmp/.specsync/changes/left-husk/deltas"
assert_pass

rm -rf "$tmp/.specsync"
assert_pass

# A copy the remote default already archived must not be told to ship, even with a
# passing review at HEAD and a verification record (#902). The upstream archive is
# added by a commit HEAD does not contain, the test `upstream_archive_of` makes.
seed="$head"
upstream="$(mktemp -d)"
trap 'rm -rf "$tmp" "$upstream"' EXIT
git init -q --bare -b main "$upstream/origin.git"
git -C "$tmp" checkout -q -b publish
mkdir -p "$tmp/.specsync/archive/changes/2026-11-06-stale-copy"
printf '{"id":"stale-copy","state":"archived","workflow_version":2}\n' \
    >"$tmp/.specsync/archive/changes/2026-11-06-stale-copy/state.json"
git -C "$tmp" add .specsync/archive
git -C "$tmp" commit -q -m "archive stale-copy upstream"
archived="$(git -C "$tmp" rev-parse HEAD)"
git -C "$tmp" remote add origin "$upstream/origin.git"
git -C "$tmp" push -q origin "$archived:refs/heads/main"
git -C "$tmp" fetch -q origin
git -C "$tmp" remote set-head origin main >/dev/null
git -C "$tmp" checkout -q main
write_change stale-copy verifying yes
assert_fail "This pull request is not finished. \`stale-copy\` is still open. Run \`specsync change status stale-copy\`."

# An archive HEAD already contains is the reopen path: still told to ship.
git -C "$tmp" merge -q --ff-only "$archived"
head="$(git -C "$tmp" rev-parse HEAD)"
printf '{"verdict":"pass","implementation_commit":"%s"}\n' "$head" >"$tmp/.specsync/changes/stale-copy/review.json"
assert_fail "This pull request is not finished. \`stale-copy\` is still open. Run \`specsync change ship stale-copy\`."

# With no remote default ref the script cannot tell, and keeps its classification.
git -C "$tmp" checkout -q -B main "$seed"
git -C "$tmp" remote remove origin
head="$seed"
printf '{"verdict":"pass","implementation_commit":"%s"}\n' "$head" >"$tmp/.specsync/changes/stale-copy/review.json"
assert_fail "This pull request is not finished. \`stale-copy\` is still open. Run \`specsync change ship stale-copy\`."

# ── #1191: a carried archive is not a missing change ──────────────────────
# A pull request whose diff adds .specsync/archive/ files carried a change and
# archived it: with no workspace left, the gate names the carried archive
# instead of advising a change that demonstrably existed. The same sentences
# are CARRIED_ARCHIVE_SENTENCE and NO_CHANGE_WORKSPACE_SENTENCE in
# src/commands/change.rs (#1184's word-for-word constraint).
carried_sentence="A SpecSync change was carried and archived by this pull request (.specsync/archive/) — nothing to add."
zero_sentence="No SpecSync change workspace on this pull request. If it changes product code, consider whether it needs a change; docs and CI-only pull requests are fine."

carried_dir="$(mktemp -d)"
trap 'rm -rf "$tmp" "$upstream" "$carried_dir"' EXIT
git init -q --bare -b main "$carried_dir/origin.git"
mkdir -p "$carried_dir/project"
project="$carried_dir/project"
git -C "$project" init -q -b main
git -C "$project" config user.email archive@specsync.dev
git -C "$project" config user.name "Archive check"
printf 'seed\n' >"$project/README.md"
git -C "$project" add README.md
git -C "$project" commit -qm seed
git -C "$project" remote add origin "$carried_dir/origin.git"
git -C "$project" push -q origin main
git -C "$project" remote set-head origin main
git -C "$project" checkout -q -b carried-pr

# The carried branch: the diff adds an archive package and no workspace is open.
printf 'code\n' >"$project/src.rs"
git -C "$project" add src.rs
git -C "$project" commit -qm "implement the carried change"
mkdir -p "$project/.specsync/archive/changes/2026-12-19-carried-change"
printf '{"id":"carried-change","state":"archived","workflow_version":2}\n' \
    >"$project/.specsync/archive/changes/2026-12-19-carried-change/state.json"
git -C "$project" add .specsync/archive
git -C "$project" commit -qm "chore(lifecycle): archive carried-change"

set +e
output="$("$script" "$project" 2>&1)"
status=$?
set -e
[[ "$status" -eq 0 ]] || { echo "carried archive must still exit 0, got ($status): $output" >&2; exit 1; }
[[ "$output" == "$carried_sentence" ]] || { echo "got: $output" >&2; echo "want: $carried_sentence" >&2; exit 1; }
[[ "$output" != *"consider whether it needs a change"* ]] || {
    echo "a pull request that carried a change must not be advised to add one: $output" >&2
    exit 1
}
[[ "$output" != "$zero_sentence" ]] || { echo "carried archive got the zero-workspace advice: $output" >&2; exit 1; }

# The genuine zero-change branch: the default branch is visible, but the diff
# adds no archive files, so the existing advice still fires.
git -C "$project" checkout -q -b docs-pr main
printf 'docs\n' >"$project/NOTES.md"
git -C "$project" add NOTES.md
git -C "$project" commit -qm "docs only"
set +e
output="$("$script" "$project" 2>&1)"
status=$?
set -e
[[ "$status" -eq 0 ]] || { echo "zero-change gate must exit 0, got ($status): $output" >&2; exit 1; }
[[ "$output" == "$zero_sentence" ]] || { echo "got: $output" >&2; echo "want: $zero_sentence" >&2; exit 1; }
[[ "$output" != *"carried and archived"* ]] || {
    echo "a genuine zero-change pull request got the carried sentence: $output" >&2
    exit 1
}

# Archive additions in the diff do not mask an open workspace: the gate still
# refuses with the not-finished sentence.
git -C "$project" checkout -q carried-pr
mkdir -p "$project/.specsync/changes/open-notes"
printf '{"state":"draft"}\n' >"$project/.specsync/changes/open-notes/state.json"
set +e
output="$("$script" "$project" 2>&1)"
status=$?
set -e
[[ "$status" -ne 0 ]] || { echo "an open change must still fail the gate: $output" >&2; exit 1; }
[[ "$output" == "This pull request is not finished. \`open-notes\` is still open. Run \`specsync change status open-notes\`." ]] || {
    echo "got: $output" >&2
    exit 1
}

# ── #1200: a nested-root Action run must not double the pathspec ─────────
# The gate runs `git diff` with cwd=root, and `git diff` resolves pathspecs
# relative to the current directory, so prefixing `rev-parse --show-prefix`
# looked for `sub/sub/.specsync/archive/` and misreported an archive-adding
# pull request with the no-change advice. The Rust producer uses the plain
# cwd-relative path; the two must agree (#1184's parity intent).
nested_dir="$(mktemp -d)"
trap 'rm -rf "$tmp" "$upstream" "$carried_dir" "$nested_dir"' EXIT
git init -q --bare -b main "$nested_dir/origin.git"
mkdir -p "$nested_dir/work"
nested="$nested_dir/work"
git -C "$nested" init -q -b main
git -C "$nested" config user.email archive@specsync.dev
git -C "$nested" config user.name "Archive check"
mkdir -p "$nested/sub"
printf 'seed\n' >"$nested/sub/README.md"
git -C "$nested" add sub
git -C "$nested" commit -qm seed
git -C "$nested" remote add origin "$nested_dir/origin.git"
git -C "$nested" push -q origin main
git -C "$nested" remote set-head origin main
git -C "$nested" fetch -q origin
git -C "$nested" checkout -q -b nested-carried-pr

# The carried branch adds an archive package under the nested root.
printf 'code\n' >"$nested/sub/src.rs"
git -C "$nested" add sub
git -C "$nested" commit -qm "implement the carried change"
mkdir -p "$nested/sub/.specsync/archive/changes/2026-12-20-nested-carried"
printf '{"id":"nested-carried","state":"archived","workflow_version":2}\n' \
    >"$nested/sub/.specsync/archive/changes/2026-12-20-nested-carried/state.json"
git -C "$nested" add sub
git -C "$nested" commit -qm "chore(lifecycle): archive nested-carried"

set +e
output="$("$script" "$nested/sub" 2>&1)"
status=$?
set -e
[[ "$status" -eq 0 ]] || { echo "nested carried archive must still exit 0, got ($status): $output" >&2; exit 1; }
[[ "$output" == "$carried_sentence" ]] || {
    echo "nested-root carried archive was misreported (doubled pathspec?): $output" >&2
    echo "want: $carried_sentence" >&2
    exit 1
}

# ── #1200: a non-main PR base ref with no origin/HEAD ─────────────────────
# A shallow Actions checkout of a `trunk`-based PR has no origin/HEAD, no
# origin/main, and no origin/master. GITHUB_BASE_REF — which GitHub sets for
# every pull_request* event and `pull_request_diff_base` already honors —
# resolves the diff ref when origin/<base> is present. Without it nothing is
# provable and the zero-change advice stays: an unprovable claim gets no new
# sentence.
trunk_dir="$(mktemp -d)"
trap 'rm -rf "$tmp" "$upstream" "$carried_dir" "$nested_dir" "$trunk_dir"' EXIT
git init -q --bare -b trunk "$trunk_dir/origin.git"
mkdir -p "$trunk_dir/project"
trunk_project="$trunk_dir/project"
git -C "$trunk_project" init -q -b trunk
git -C "$trunk_project" config user.email archive@specsync.dev
git -C "$trunk_project" config user.name "Archive check"
printf 'seed\n' >"$trunk_project/README.md"
git -C "$trunk_project" add README.md
git -C "$trunk_project" commit -qm seed
git -C "$trunk_project" remote add origin "$trunk_dir/origin.git"
git -C "$trunk_project" push -q origin trunk
git -C "$trunk_project" fetch -q origin
# A shallow Actions checkout has no origin/HEAD; `git fetch` would otherwise
# set it from the remote's HEAD, so delete it here.
git -C "$trunk_project" remote set-head origin --delete >/dev/null
git -C "$trunk_project" checkout -q -b trunk-carried-pr

printf 'code\n' >"$trunk_project/src.rs"
git -C "$trunk_project" add src.rs
git -C "$trunk_project" commit -qm "implement the carried change"
mkdir -p "$trunk_project/.specsync/archive/changes/2026-12-20-trunk-carried"
printf '{"id":"trunk-carried","state":"archived","workflow_version":2}\n' \
    >"$trunk_project/.specsync/archive/changes/2026-12-20-trunk-carried/state.json"
git -C "$trunk_project" add .specsync/archive
git -C "$trunk_project" commit -qm "chore(lifecycle): archive trunk-carried"

# The PR base ref resolves the diff: the carried sentence fires.
unset GITHUB_BASE_REF
export GITHUB_BASE_REF=trunk
set +e
output="$("$script" "$trunk_project" 2>&1)"
status=$?
set -e
[[ "$status" -eq 0 ]] || { echo "trunk carried archive must still exit 0, got ($status): $output" >&2; exit 1; }
[[ "$output" == "$carried_sentence" ]] || {
    echo "non-main base ref was not resolved: $output" >&2
    echo "want: $carried_sentence" >&2
    exit 1
}

# Without the variable there is still no provable default branch, and the
# zero-change advice stays.
unset GITHUB_BASE_REF
set +e
output="$("$script" "$trunk_project" 2>&1)"
status=$?
set -e
[[ "$status" -eq 0 ]] || { echo "zero-change gate must exit 0, got ($status): $output" >&2; exit 1; }
[[ "$output" == "$zero_sentence" ]] || {
    echo "got: $output" >&2
    echo "want: $zero_sentence" >&2
    exit 1
}

# Sentence parity (#1184's constraint): both sentences live word for word in
# src/commands/change.rs, as single-line constants.
repo_root="$(cd "$(dirname "$0")/../.." && pwd)"
for sentence in "$carried_sentence" "$zero_sentence"; do
    grep -qF -- "$sentence" "$repo_root/src/commands/change.rs" || {
        echo "src/commands/change.rs does not carry the sentence word for word: $sentence" >&2
        exit 1
    }
done

echo "archive readiness ok"
