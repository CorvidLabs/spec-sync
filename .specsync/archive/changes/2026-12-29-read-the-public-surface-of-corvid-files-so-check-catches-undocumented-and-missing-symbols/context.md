---
change: read-the-public-surface-of-corvid-files-so-check-catches-undocumented-and-missing-symbols
artifact: context
---

# Context

Corvid is a new language by CorvidLabs. Its files end in `.cv`, and SpecSync 6.6.0 does not recognise them: a spec that
documents a real Corvid function fails with "no matching export found", and a spec that omits one passes
`check --strict`. Corvid's logging package is the first one waiting for this, and its spec stays off until then.

hi: CHECK-7 already states the want. No new criterion has been captured.

## Status

The code was written before this record, on the branch of pull request 1217, and is open for review there. This record
describes it. Nothing here is approved.
