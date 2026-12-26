---
id: a-delete-under-a-copy-with-several-mates-is-refused
kind: issue
title: Deleting a feature is refused where a copy of its body holds several mates
status: open
opened: 2026-12-26
priority: P1
cost: M
---

Found by the review of PR 11560, by running it, on main and on that branch. A
block `A`, a chamfer `F` of it (or a union with a boss), and a copy of `F`
placed beside `A` by several mates, each of which selects a face of `F` on its
own side. This is how `fixture::slid(doc, A, F, by)` places one. Deleting `F`
(or the boss) by the gesture is refused, and nothing is deleted:
`MateRefused { NotOnTheCopy }`.

**Why.** DM6 (`crates/editor-core/REFERENCES.md`) hands the copy the block, at
its source and at each mate's own side. `fate`
(`crates/editor-core/src/continuation.rs`) writes one `SetParam` a seat, the
source first. The door admits the whole bundle at each side it writes
(`admit_mate`), so while one side is written the next one still selects in `F`,
which the copy no longer copies. No order of single seats is legal. With one
mate the order is enough, and that case works
(`a_mated_copy_is_handed_the_body_and_its_mate_the_names` in
`crates/editor-core/tests/delete_hands_over.rs`).

**The likely fix**: write the bundle whole after the source, by
`DocEdit::SetConstraints`, which keeps the id of each constraint that it writes
again. The other half of the same ground is
`re-pointing-a-mated-placements-source-leaves-a-document-no-save-takes.md`: the
source door asks nothing about the mates. Whichever shape that row takes, one
edit that moves a source with its mates' own sides, serves both.

**Done when** the delete lands for a copy placed by three mates, its mates keep
their ids, and the document saves.
