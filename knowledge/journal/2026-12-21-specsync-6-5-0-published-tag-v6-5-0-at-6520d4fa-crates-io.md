---
id: 2026-12-21-specsync-6-5-0-published-tag-v6-5-0-at-6520d4fa-crates-io
title: "specsync 6.5.0 published: tag v6.5.0 at 6520d4fa, crates.io, GitHub release, isolated install verified (Leif 'Approve 6.5.0' 21:39:37 MT via t1x6)"
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-21
time: 2026-12-21T06:08:47Z
kind: shipped
links: []
actor:
  - terminal: t27g
---
# specsync 6.5.0 published: tag v6.5.0 at 6520d4fa, crates.io, GitHub release, isolated install verified (Leif 'Approve 6.5.0' 21:39:37 MT via t1x6)

Tag v6.5.0 (SSH-signed) pushed at the release-prep merge 6520d4fa (PR #1201); GitHub release published; cargo publish --locked succeeded ('Published specsync v6.5.0 at registry crates-io'); a clean cargo install specsync --version 6.5.0 --locked into an isolated root with a fresh target directory on macOS arm64 succeeded and the installed specsync --version printed specsync 6.5.0. Known flake (watch_exact_source_edits, CI load, #1199) disclosed in the release notes.

