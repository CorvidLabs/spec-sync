- The review staleness check now ignores the same path set verification staleness
  ignores: `.chough/archive/`, `.chough/bugs/` and `.chough/sessions/`, read from the
  one validated `verification_ignored_paths` list both checks share (#1193). Committing
  or modifying Chough's own records after a review no longer stales the review, so
  `change ship` and `change finalize` proceed when the reviewed implementation files are
  untouched; any file outside the set still stales the review exactly as before.
  `change status` shows the review ignore-set equal to the verification one, printing
  both lines from the same list.
