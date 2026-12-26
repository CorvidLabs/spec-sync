---
change: leave-files-git-ignores-out-of-spec-coverage
artifact: design
---

# Design

`ignored_by_git` runs one `git ls-files --others --ignored --exclude-standard --directory` over the selected source
folders, with literal pathspecs and the clean environment `git_cmd` sets. `--others` keeps tracked files out of the
answer, and `--directory` names a wholly ignored folder once, so a large ignored tree is neither listed nor walked.

The coverage walk skips an ignored entry before it reads it. Two things a project states itself win over an ignore rule:
a file a spec names in `files:`, and a folder a person wrote in `source_dirs`. A folder found by scanning is not such a
statement.

When Git cannot answer, nothing is treated as ignored, so the measurement can only be stricter.

## Limits

- The MCP server measures a copy of the project without its Git data, so `specsync_coverage` and `specsync_check` still
  count ignored files there.
- Ignore rules in a person's own global Git configuration apply too, as they do for `git status`.
