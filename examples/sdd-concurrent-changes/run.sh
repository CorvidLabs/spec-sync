#!/usr/bin/env bash
set -euo pipefail

bin="${SPECSYNC_BIN:-specsync}"
root="$(mktemp -d)"
trap 'rm -rf "$root"' EXIT

cd "$root"
git init -b main >/dev/null
git config user.email example@specsync.dev
git config user.name "SpecSync Example"
printf '# Ordered changes\n' > README.md
"$bin" init >/dev/null
git add .
git commit -m "Initialize example" >/dev/null

create_change() {
  local description="$1"
  local path="$2"
  local output_name="$3"
  local created
  local id
  created="$("$bin" change new "$description" --kind operations --path "$path" \
    --no-spec-change --rationale "Operational ordering only" --json)"
  id="$(printf '%s' "$created" | python3 -c 'import json,sys; print(json.load(sys.stdin)["change"]["id"])')"
  printf -v "$output_name" '%s' "$id"
  "$bin" change answer "$id" acceptance_criteria "$description is complete" >/dev/null
  "$bin" change answer "$id" public_contract no >/dev/null
  "$bin" change answer "$id" architecture_risk no >/dev/null
  local dir=".specsync/changes/$id"
  printf '# Context\n\n%s\n' "$description" > "$dir/context.md"
  printf '%s\n' \
    '# Plan' \
    '' \
    '## Approach' \
    '' \
    "$description" \
    '' \
    '## Out of scope' \
    '' \
    'The other change stays a separate record.' \
    '' \
    '## Steps' \
    '' \
    'Approve, then verify only after every prerequisite is archived.' \
    '' \
    '## Risks' \
    '' \
    'Verifying the dependent change first would hide the ordering rule.' \
    '' \
    '## Constraints consulted' \
    '' \
    'none' \
    > "$dir/plan.md"
  printf '# Testing\n\nOrdering is verified by lifecycle gates.\n' > "$dir/testing.md"
}

# The delivered artifacts must exist: fix-1190 requires each affected path to be
# a real file at `change new` time.
mkdir -p ops/service ops/platform
printf '# Service runbook\n' > ops/service/runbook.md
printf '# Platform runbook\n' > ops/platform/runbook.md
git add ops
git commit -m "Add the operations runbooks the changes deliver" >/dev/null

create_change "Deploy dependent service" "ops/service/runbook.md" first
create_change "Provision prerequisite" "ops/platform/runbook.md" second
"$bin" change depend "$first" "$second" >/dev/null
"$bin" change approve "$first" --actor "Example Scope Owner" >/dev/null
"$bin" change approve "$second" --actor "Example Scope Owner" >/dev/null

if "$bin" change check "$first" >/dev/null 2>&1; then
  echo "dependent change verified before prerequisite" >&2
  exit 1
fi

"$bin" change check "$second" --commit >/dev/null
"$bin" change review "$second" --reviewer "Example Independent Reviewer" >/dev/null
"$bin" change finalize "$second" >/dev/null
"$bin" change check "$first" --commit >/dev/null
"$bin" change review "$first" --reviewer "Example Independent Reviewer" >/dev/null
# Finalize commits each archive move.
"$bin" change finalize "$first" >/dev/null
"$bin" change audit

printf '\nConcurrent-change example passed in %s\n' "$root"
