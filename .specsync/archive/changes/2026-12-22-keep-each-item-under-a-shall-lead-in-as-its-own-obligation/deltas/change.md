---
change: keep-each-item-under-a-shall-lead-in-as-its-own-obligation
artifact: delta
module: change
---

## MODIFIED

### REQUIREMENT REQ-change-normative-loss-001

`change check` SHALL refuse to materialize a `## MODIFIED` item when the block it would write drops a SHALL sentence or an acceptance-criterion bullet that the current canonical block contains. A sentence or bullet SHALL count as kept when its words still occur, in the same order, inside one sentence or one acceptance-criterion bullet of the new block after CRLF is folded to LF and runs of spaces, tabs and newlines are collapsed. A Markdown list item SHALL end the sentence before it, so words from two list items do not keep one sentence. When a sentence that contains SHALL is still open where a list begins, each item of that list SHALL be compared together with that sentence as one obligation, unless the item contains SHALL itself. This SHALL also hold for a nested list. A heading SHALL end the open sentence, so acceptance-criterion bullets are not joined to the requirement text. An acceptance-criterion heading SHALL be recognized with or without a trailing colon, in either case, with surrounding asterisks, and with optional closing hashes. An indented continuation line SHALL be part of the bullet it continues. A bullet marker SHALL be recognized when a tab follows it. An ordered bullet SHALL be recognized when a parenthesis follows the number. A period SHALL end a sentence when it ends the text or is followed by whitespace. Closing quotes between that period and the whitespace SHALL NOT keep the sentence open. A letter or number outside ASCII SHALL count as part of a word. An added word inside a sentence SHALL be kept. A deleted or replaced word SHALL NOT. Reordering sentences or bullets, and renaming the requirement heading, SHALL be kept. A difference that is only whitespace or line endings SHALL be kept. A bare carriage return SHALL stay content. A `## REMOVED` requirement SHALL be refused even when the block holds no SHALL sentence and no acceptance-criterion bullet, because removing the requirement drops the block. A `## REMOVED` spec section SHALL be refused only when it would drop a SHALL sentence or an acceptance-criterion bullet. The refusal SHALL name every lost sentence or bullet verbatim, the canonical file, and the requirement id or section name, and SHALL name `specsync change check <id> --allow-loss <digest>` as the command that proceeds. `<digest>` SHALL be the effective definition approval's digest or a prefix of it at least 12 hexadecimal characters long. Without a matching `--allow-loss`, the canonical file SHALL stay unchanged. `--allow-loss` SHALL NOT replace the refusal that the canonical block changed after approval, and that refusal SHALL be the one reported when both apply. `change audit` and acceptance SHALL report the same loss once the approved body is intact and the canonical base is current.

#### Acceptance Criteria

- A modified requirement that drops a SHALL sentence and an acceptance-criterion bullet is refused, the refusal quotes both and names the file and requirement id, and the file is unchanged.
- The same check with `--allow-loss` set to the definition approval digest, or to its first 12 hexadecimal characters, writes the block. A shorter or different digest does not.
- A modified requirement that only adds a SHALL sentence and a bullet is written. Reordering those sentences and bullets, and a renamed heading, are written. A CRLF-only difference is written.
- Removing a requirement is refused until `--allow-loss` matches, and then the requirement is removed.
- When the canonical requirement gained text after approval, `change check` refuses with the changed-since-approval error even if `--allow-loss` is present.
- A heading `Acceptance Criteria:` whose wrapped bullet loses its continuation is refused.
- Replacing `SHALL NOT` in one sentence while another sentence still contains those words is refused.
- Dropping a non-ASCII word from a sentence that contains a decimal is refused.
- Changing `The tool SHALL NOT write the file.` into `The tool SHALL write to it. Dry-run SHALL NOT write the file.` is refused.
- A following sentence that starts with a backtick is refused when it would hide a dropped SHALL NOT.
- A following sentence that starts with a lowercase letter is refused when it would hide a dropped SHALL NOT.
- Splitting one SHALL sentence across two list items is refused.
- Dropping one item from a list under `The tool SHALL refuse when:` is refused, and the refusal quotes that sentence with the dropped item.
- Dropping an item from a list nested under such an item is refused.
- Reordering the items of such a list, or adding an item, is written.
- Moving `SHALL NOT write the file` into an item that names a different subject is refused.
- An acceptance bullet whose number is followed by a parenthesis is refused when it is dropped.
- A bullet whose marker is followed by a tab is refused when it is dropped.
- An acceptance heading with closing hashes whose bullet is dropped is refused.
- Keeping a quoted SHALL sentence and dropping the note after the closing quote is written.
