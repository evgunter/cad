---
id: a-copied-part-file-takes-add-part-away-with-duplicate-id
kind: issue
title: A part file copied in a file manager refuses the whole Add part list with DuplicateId
status: open
opened: 2026-12-14
priority: P2
refs: [a-save-is-refused-beside-a-file-whose-header-does-not-read]
cost: M
---


## Finding

Found in review of PR 9272 (the part-product lane, `ux/part-product`).

Scenario: a folder holds `pin.pncad` (a part with a product) and the
plate being edited. The person copies `pin.pncad` in a file manager,
which makes `pin copy.pncad` with the same `id:` header. In the plate,
**Add part…** now lists nothing. The chooser shows the store's refusal
in place of the list ("… DuplicateId …"), so no part in the folder can
be added, the untouched ones included.

The refusal is `pncad/src/workspace.rs` `scan`'s
`WorkspaceError::DuplicateId`, which refuses the whole folder. PR 9272
gave the readers (the viewer's chooser and resolver, through
`Workspace::open_reporting` and `DirResolver::listing`) a scan that
sets aside a head whose header does not read. It still refuses the
folder on a duplicate id, because which of the two files is the
document is a question the store has to answer, and a write door needs
ids to be unique.

## Recourse

Decide what a reader does with two heads of one id: list both,
greyed, with the store's sentence naming the pair and a recourse
("give one of them a new identity: Save as a new document", or delete
one). Leave the other documents addable. Whether a write door beside
such a pair still refuses is this program's call.
