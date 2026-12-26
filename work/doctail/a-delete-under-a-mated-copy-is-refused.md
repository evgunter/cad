---
id: a-delete-under-a-mated-copy-is-refused
kind: issue
title: Deleting a feature is refused where a copy of its body is placed by a mate
status: open
opened: 2026-12-26
priority: P1
cost: M
---

Found by the review of PR 11560, by running it, on main and on that branch. A
block `A`, a chamfer `F` of it (or a union with a boss), and a copy of `F`
placed beside `A` by a mate, whose own side selects a face of `F`
(`fixture::slid(doc, A, F, by)` places one so). Deleting `F`, or the boss, by
the gesture is refused, and nothing is deleted: `MateRefused { NotOnTheCopy }`.

**Why.** DM6 (`crates/editor-core/REFERENCES.md`) hands the copy the block, at
its source and at each mate's own side. `fate`
(`crates/editor-core/src/continuation.rs`) writes one `SetParam` a seat. The
door admits the bundle at each of them (`admit_mate`), and a mate's own side has
to select in the body that is copied. So between the two edits the document is
refused. Both orders were run, for a copy with one mate: the source first, and
the side first.

**The likely fix**: one edit that moves a placement's source with its mates' own
sides, keeping the ids of the constraints. `DocEdit::SetConstraints` keeps ids,
but writes the bundle alone. The same edit is wanted by
`re-pointing-a-mated-placements-source-leaves-a-document-no-save-takes.md`,
which is the source door on the same ground.

**Done when** the delete lands for a copy placed by one mate and by three, the
mates keep their ids, and the document saves.
