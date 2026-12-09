---
change: refresh-serde-json-lockfile-for-rustsec-2026-0649-rustsec-2026-0650-and-rustsec-2026-0659
artifact: tasks
---

# Tasks

- [x] Resolve serde_json 1.0.157 and confirm the lockfile diff is only that package, the new foldhash 0.2.0 entry, and the hashbrown foldhash line that distinguishes 0.1.5.
- [x] Run cargo audit 0.22.2 and confirm RUSTSEC-2026-0649, RUSTSEC-2026-0650, and RUSTSEC-2026-0659 clear.
