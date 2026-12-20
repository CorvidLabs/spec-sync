---
kind: evidence
id: 2026-12-20-tc-cmd-change-carried-archive-gets-its-own-sentence
aliases: []
claim: "Ran cargo test --locked --test cmd_change -- --exact a_pull_request_that_carried_and_archived_a_change_gets_the_carried_archive_sentence for TC-cmd_change-carried-archive-gets-its-own-sentence: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cmd_change-carried-archive-gets-its-own-sentence]
case_digest: [d2e6f0c96b7b7e58ea4f89a8dc732ce9db9328e22799265aa3f81d88ecdc49f1]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - cmd_change
  - "--"
  - "--exact"
  - a_pull_request_that_carried_and_archived_a_change_gets_the_carried_archive_sentence
exit_code: 0
tests_run: 1
duration_seconds: 1
revision: cb16ddef451dd69e2614c0cb762f5b0309b4c1fd
content: d0f13b0f8c15a5bdbd1c63f961ffd0a859276c81259721b26b5e44dff2c3a03e
environment: local-macos-arm64
fingerprint: sha256:02ea7d2ec898257d21fc10eb42dc61c19381ad2ee3aab07b096aa3a512b8f3df
criteria: [CHANGE-18]
requirements: [REQ-cmd-change-051]
contracts: [specs/cmd_change/cmd_change.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-20T07:38:09Z
actor:
  - terminal: t2bd
---
**Ran cargo test --locked --test cmd_change -- --exact a_pull_request_that_carried_and_archived_a_change_gets_the_carried_archive_sentence for TC-cmd_change-carried-archive-gets-its-own-sentence: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision cb16ddef451d, observed 2026-12-20T07:38:09Z. The raw log stays in the machine-local store.
