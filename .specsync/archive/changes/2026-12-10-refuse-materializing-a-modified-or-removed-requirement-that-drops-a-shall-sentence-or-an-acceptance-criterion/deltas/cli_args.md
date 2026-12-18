## ADDED

### REQUIREMENT REQ-cli-args-028

The CLI argument surface for `change check` SHALL accept `--allow-loss <digest>`. A bare `change check` SHALL leave it unset. The flag SHALL combine with `--commit` and `--push`. Help text SHALL expose it.

#### Acceptance Criteria

- Parsing `change check <id> --allow-loss` with a digest sets that value.
- Parsing bare `change check` leaves the value unset.
- Help text names `--allow-loss`.
