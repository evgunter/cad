---
id: a-save-is-refused-beside-a-file-whose-header-does-not-read
kind: issue
title: A save is refused because another file in the folder has an unreadable header
status: open
opened: 2026-12-14
priority: P2
refs: [a-copied-part-file-takes-add-part-away-with-duplicate-id]
cost: M
---


## Finding

Found in review of PR 9272 (the part-product lane, `ux/part-product`).

Scenario: a folder holds `pin.pncad` and `plate.pncad`. A write of
`pin.pncad` is interrupted, leaving it empty, or a `.pncad` in the
folder is otherwise damaged. Saving the plate is then refused. Every
write door scans the folder strictly (`crates/pncad/src/workspace.rs`,
`Workspace::locked` → `scan`), and a `.pncad` whose `id:` header does
not read refuses the whole scan with `WorkspaceError::Header`. One bad
sibling makes every other document in the folder unsavable, and a new
document cannot be saved into it.

**The person sees it today.** The viewer's status line reads
"workspace: `…/empty.pncad` refused: persist: no `id: <32 lowercase
hex>` header line (found: "") — regenerate the file from its source
recipe with a current build …". The document stays untitled, so Add
part stays greyed. That recourse is the persist layer's, for an
old-format file. It does not fit an interrupted write, where the act is
to delete or restore the damaged file.

**Invisible to a test row:** `viewer::app::drive::Driver::save`
performs `SessionOp::Save` and answers only whether the app settled,
so a row that `expect`s the save passes while the save was refused.
PR 9272's reviewer row `an_unreadable_header_beside_a_part_leaves_the_part_addable`
was red for that reason. It now writes the damaged file after the
plate's save.

PR 9272 gave the readers (the Add part chooser and resolution) a scan
that sets such a file aside (`Workspace::open_reporting`). It left the
write doors strict: a head the store cannot read may hold the id being
written, so the uniqueness guarantee is this program's to relax.

## Recourse

Decide whether a write door may proceed beside a head it cannot read,
and on what evidence that the head is not the written id's. Either
way, say the refusal with an act that fits a damaged file (delete or
restore it). Make `Driver::save` answer the save's refusal.
