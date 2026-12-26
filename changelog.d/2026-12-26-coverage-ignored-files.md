- Coverage leaves out untracked files that Git ignores, so an editor addon copied into a worktree no longer fails
  `--require-coverage`. A spec that names an ignored file, or a `source_dirs` entry for an ignored folder, keeps it
  measured. The MCP tools measure a copy without Git data and still count such files
  (REQ-validator-ignored-sources-001, REQ-git-utils-ignored-paths-001, #1187).
