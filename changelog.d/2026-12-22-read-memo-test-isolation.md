- Tests that turn on the run-scoped read memo no longer affect tests running beside them. The memo was shared by the
  whole test process, so other tests' reads could use up its budget, which failed
  `test_read_memo_published_slots_keep_serving_after_budget` in CI. The released binary behaves as before.
