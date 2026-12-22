#!/bin/sh
# Fail while the commit still tracks a Chough session folder.
#
# A session under .chough/sessions/ is work in progress. Finishing it turns it into one
# story, .chough/archive/sessions/<key>.md, and removes the folder. A pull request that
# merges before that leaves the folder on the default branch for good.
set -eu

cd "${1:-.}"
files=$(git -c core.quotePath=off ls-files -- .chough/sessions)
sessions=$(printf '%s\n' "$files" | sed -n 's|^\.chough/sessions/\([^/]*\)/.*|\1|p' | sort -u)

if [ -z "$sessions" ]; then
    echo "No unfinished Chough session."
    exit 0
fi

echo "This pull request still carries unfinished Chough sessions:"
printf '%s\n' "$sessions" | sed 's/^/  /'
echo "Finish each one, run 'chough doctor --fix', commit the result and push."
echo "::error::Unfinished Chough sessions under .chough/sessions/: $(printf '%s\n' "$sessions" | tr '\n' ' ')"
exit 1
