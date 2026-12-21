---
change: coverage-for-the-6-5-0-release-prep-version-surfaces
artifact: context
---

# Context

The 6.5.0 release-prep change (branch release/6.5.0-prep) bumps the version
and assembles the changelog per Leif's 'Approve 6.5.0' (21:39:37 MT via t1x6's
release interview). The release candidate validator
(.github/scripts/test-validate-release-candidate.py) requires every version
surface — README and site Action pins, CI/Trust candidate versions, package
metadata, changelog section and compare links — to read 6.5.0, and the audit
gate requires those changed surfaces to be covered by an active change, hence
this no-spec-change workspace. The reworded REQ-cmd-change-051 AC ships on the
same branch through its own change.

## Status
Approved (relayed claim), verified, archived on the release-prep PR.
