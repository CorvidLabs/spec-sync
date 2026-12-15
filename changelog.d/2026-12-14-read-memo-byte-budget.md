- The run-scoped read memo now tracks the summed bytes of the reads it has published and
  stops memoising new reads once that aggregate reaches a fixed 256 MiB budget: a read after
  the budget reads live and records nothing, while already-published slots keep serving their
  bytes until the span ends, so the span's one-view guarantee holds for every published path
  and retained memory stays bounded (#1174).
