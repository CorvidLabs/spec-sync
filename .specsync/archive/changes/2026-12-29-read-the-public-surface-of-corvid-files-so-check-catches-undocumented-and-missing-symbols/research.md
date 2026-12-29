---
change: read-the-public-surface-of-corvid-files-so-check-catches-undocumented-and-missing-symbols
artifact: research
---

# Research

- Observed on 6.6.0: `.cv` is an unknown extension, so no symbol of a Corvid file is read.
- Corvid marks what other packages may use with `pub`; there is no export list and no underscore convention.
- Corvid's block comments nest, and its strings hold code in `{expr}`, so one regex over the raw text is not enough.
- There is no published tree-sitter grammar for Corvid, so the regex path is the only one.
- Compared with the tokens of the Corvid compiler on 196 files with `pub` added at random: all 216 names agree.
