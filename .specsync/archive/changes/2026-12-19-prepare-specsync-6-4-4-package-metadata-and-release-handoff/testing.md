---
change: prepare-specsync-6-4-4-package-metadata-and-release-handoff
artifact: testing
---

# Testing

- validate-release-version.py exit 0 (was exit 1 before the pin moves: red
  first).
- validate-workflow-runtime-pins.py exit 0.
- test-validate-release-candidate.py: 67 tests, OK.
- fledge lanes run pre-push: PASS (fmt, check, 62 specs, 100% coverage).
- The lifecycle gate itself is the acceptance run: it refused before this
  change, passes after.

## Publication receipts (appended post-merge per the review-thread commitment)

- rc v6.4.4-rc.1 qualified on both lanes (release run 50504250490: resolve, validate, ubuntu qualify, macos qualify — all success).
- Promoted via `gh workflow run release.yml -f rc_tag=v6.4.4-rc.1` (run 50512758589, completed success): final annotated tag `v6.4.4` (98b09236) minted, GitHub release published 2026-12-19T16:53:31Z with six release binaries (linux x86_64 + aarch64, musl variants, macos x86_64 + aarch64, each with sha256).
- crates.io: `cargo publish --locked` from the tagged tree — `Published specsync v6.4.4 at registry crates-io` (owner 0xLeif verified before publish).
- Clean-install observation: `cargo install specsync --version 6.4.4 --locked` into an isolated root with a fresh target dir succeeded; `specsync --version` printed `specsync 6.4.4`.
