---
change: prepare-specsync-6-4-4-package-metadata-and-release-handoff
artifact: requirements
---

# Requirements

No module requirements change. The operations contract this change satisfies
is the release checklist the validators already enforce:

- `validate-release-version.py` exits 0: 6.4.4 consistent across Cargo.toml,
  the packaged-action consumer, trust.yml, README/docs pins and the 12
  candidate-test fixture anchors.
- `validate-workflow-runtime-pins.py` exits 0.
- The lifecycle gate passes on the release PR with this change covering the
  meaningful paths.
