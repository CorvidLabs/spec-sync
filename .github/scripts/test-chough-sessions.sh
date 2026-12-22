#!/bin/sh
# Tests for chough-sessions.sh, in a disposable repository.
set -eu

script="$(cd "$(dirname "$0")" && pwd)/chough-sessions.sh"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
GIT_CONFIG_GLOBAL=/dev/null
export GIT_CONFIG_GLOBAL

fail() { echo "FAIL: $*" >&2; exit 1; }
passes() { out=$(sh "$script" "$work/repo" 2>&1) || fail "$1: expected a pass, got: $out"; }
refuses() {
    if out=$(sh "$script" "$work/repo" 2>&1); then fail "$1: expected a refusal, got: $out"; fi
    case "$out" in *"$2"*) ;; *) fail "$1: expected '$2' in: $out" ;; esac
}
g() { git -C "$work/repo" "$@"; }

mkdir "$work/repo"
g init -q
passes "a repository without Chough"

mkdir -p "$work/repo/.chough/archive/sessions" "$work/repo/.chough/sessions/2026-01-01-one/evidence"
echo story >"$work/repo/.chough/archive/sessions/2026-01-01-zero.md"
g add -A
passes "an archived story alone"

echo open >"$work/repo/.chough/sessions/2026-01-01-one/session.md"
passes "a session Git does not track"
g add -A
refuses "a tracked session" "2026-01-01-one"
refuses "the refusal names the fix" "chough doctor --fix"

g rm -q --cached .chough/sessions/2026-01-01-one/session.md
rm "$work/repo/.chough/sessions/2026-01-01-one/session.md"
echo left >"$work/repo/.chough/sessions/2026-01-01-one/evidence/run.md"
g add -A
refuses "leftover evidence without a session.md" "2026-01-01-one"

mkdir "$work/repo/.chough/sessions/2026-01-02-two"
echo open >"$work/repo/.chough/sessions/2026-01-02-two/session.md"
g add -A
refuses "every session is named" "2026-01-02-two"

mkdir "$work/plain"
if sh "$script" "$work/plain" >/dev/null 2>&1; then fail "a folder that is not a repository must not pass"; fi
echo "chough-sessions tests passed"
