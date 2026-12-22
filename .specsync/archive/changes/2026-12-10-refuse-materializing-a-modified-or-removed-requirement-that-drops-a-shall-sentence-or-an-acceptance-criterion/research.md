---
change: refuse-materializing-a-modified-or-removed-requirement-that-drops-a-shall-sentence-or-an-acceptance-criterion
artifact: research
---

# Research

`apply_markdown_block` replaces a `## MODIFIED` block with the delta body and deletes a `## REMOVED` block. `ensure_approved_delta_bases_current` compares a digest of the canonical block with the digest stored at definition approval. It refuses when those differ. It does not read the sentences inside either body. `canonical_delta_body` folds CRLF to LF and leaves a bare carriage return in place.

The definition approval's digest is `ApprovalRecord.digest`, produced by `definition_digest` for the effective definition approval. For a workflow v2 change that is the scope digest. The ledger already shows it as a 64-character hex string. The hatch accepts that string or a prefix of at least 12 hex characters, the short length this repository already uses for commit ids.

The tob reports (pull requests 105, 107 and 109) are the incidents: a materialized change deleted SHALL sentences and acceptance-criterion bullets from `REQ-core-54`, and the tests did not cover the dropped wording, so verification stayed green.
