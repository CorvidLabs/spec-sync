- An archived change whose bytes reached the default branch both by a squash and by a merge of its own branch now
  authenticates against the commit on its own branch. SpecSync could miss that commit, or pick the squash, and refuse a
  genuine archive (REQ-change-archive-ancestry-001).
