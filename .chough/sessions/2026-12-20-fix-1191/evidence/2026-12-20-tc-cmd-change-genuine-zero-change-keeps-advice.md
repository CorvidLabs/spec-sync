---
kind: evidence
id: 2026-12-20-tc-cmd-change-genuine-zero-change-keeps-advice
aliases: []
claim: "Ran cargo test --locked --test cmd_change -- --exact a_genuine_zero_change_product_pull_request_keeps_the_existing_advice for TC-cmd_change-genuine-zero-change-keeps-advice: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cmd_change-genuine-zero-change-keeps-advice]
case_digest: [e83f2fd4c9397bf80536b09771f1d980a4994359ce3a65ec0f02fef7e448c24f]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - cmd_change
  - "--"
  - "--exact"
  - a_genuine_zero_change_product_pull_request_keeps_the_existing_advice
exit_code: 0
tests_run: 1
duration_seconds: 0
revision: cb16ddef451dd69e2614c0cb762f5b0309b4c1fd
content: d0f13b0f8c15a5bdbd1c63f961ffd0a859276c81259721b26b5e44dff2c3a03e
environment: local-macos-arm64
fingerprint: sha256:64745ba3aeed25a1a4d72bb92b1e23ccb235db81e06206ecf1070f792c66f7c1
criteria: [CHANGE-18]
requirements: [REQ-cmd-change-051]
contracts: [specs/cmd_change/cmd_change.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-20T07:38:10Z
actor:
  - terminal: t2bd
---
**Ran cargo test --locked --test cmd_change -- --exact a_genuine_zero_change_product_pull_request_keeps_the_existing_advice for TC-cmd_change-genuine-zero-change-keeps-advice: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision cb16ddef451d, observed 2026-12-20T07:38:10Z. The raw log stays in the machine-local store.
