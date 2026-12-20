- `affected_paths` entries are validated as paths: `change new` refuses an entry
  that is not an existing repo-relative file or an existing directory prefix with
  a trailing slash, quoting the entry; the approval's affected-paths check names
  the same finding on a draft, which `change ready` surfaces; and a prose-looking
  entry (a space followed by a lowercase word, a semicolon, or a parenthesis)
  warns at `change approve` and `change check` output without ever refusing
  (REQ-change-178, REQ-cmd-change-048).
- `change ship-status` now runs the same meaningful-changed-paths-versus-
  affected-paths coverage comparison `change audit --strict` runs, through one
  shared implementation: uncovered meaningful paths are named as a blocker with
  audit's sentence, `ready_to_finalize` is false, and the command exits 1, so
  readiness no longer says "ready to finalize" while audit would refuse the
  delivery (REQ-cmd-change-049, #1190).