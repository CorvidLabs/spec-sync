---
change: fix-1190
artifact: plan
---

# Plan

## Approach

Three small layers, all reading existing state:

1. **Path-shape validation** (REQ-change-178, REQ-cmd-change-048): at
   `change new` and `change ready`, resolve every affected_paths entry
   against the repository — an existing repo-relative file, or an existing
   directory prefix explicitly allowed (trailing slash). Refuse at new; name
   a finding at ready. A cheap prose heuristic (spaces followed by words,
   semicolons, parentheses) warns at approve/check.
2. **Ship-status coverage** (REQ-cmd-change-049): call the audit's
   meaningful-paths-vs-affected-paths comparison from `change ship-status`;
   blocker + exit 1 with audit's sentence when coverage fails;
   `ready_to_finalize` true only when it passes.

## Steps

1. Extract/reuse the audit coverage comparison as an internal function.
2. Add affected_paths validation to `change new` and `change ready`.
3. Wire the coverage comparison into `change ship-status` blockers.
4. Add the prose-entry warning to approve/check output.
5. Red-first tests for AC1–AC5 in the cmd_change and change test files.

## Out of scope

- Rewriting archived changes; changing audit semantics; new CLI flags.

## Risks

- False positives on generated paths that do not exist yet (new modules) —
  the allowed-prefix rule plus the ready finding (not a hard new-refusal)
  keeps the escape hatch.
- Ship-status latency: the coverage comparison is already computed by audit;
  reuse keeps it cheap.

## Constraints consulted

- REQ-cmd-change-045/046/047: ship-status blocker and sentence conventions —
  the new blocker follows the same shape.
- The renewal demand ("scope approval requires renewal because affected paths
  added/removed") is good design that fires too late; validation moves the
  first line of defense earlier without touching it.