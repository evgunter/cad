---
id: a-boolean-parting-after-the-output-merge-leaves-a-mergeable-pair
kind: issue
title: The Boolean's parting of an edge lying in a curved face runs after the output merge and leaves a mergeable planar pair that check 12 refuses
status: closed
closed: 2026-12-07
opened: 2026-12-06
priority: P1
cost: M
---


Filed by HELDRECORDS' `stack-land` lane (PR 7481's merge of main, 2026-12-06).

## What

On the split-on branch before it took main, `a_pierce_held_in_a_curved_face`'s cylinder-wall
and twice-pierced-wall rows built every op and order, the subtraction
with the held operand second included. Main had refused that one
`EdgeInFace` (`CurvedFace`), and PR 7783 lifted that refusal. With main's
tier 3 check 12 (maximal faces, Ev's PR 7891 ruling, `validate.rs`
`MergeableFacesAtRest`), that subtraction now refuses `ResultInvalid`
with two mergeable planar pairs, e.g.
`MergeableFacesAtRest { edge: EdgeKey(21v3), faces: [FaceKey(12v5), FaceKey(14v1)] }`.

The order of the Boolean's stages is the likely cause.
`boolean/ops.rs` merges the output's coplanar faces in `finish_output`
(`merge_coplanar_faces_unjoined`), then carries, then runs
`slit::part_riders`. A parting that divides a face, or leaves planar
faces either side of an edge it mints, is never offered to the merge
that check 12 reads by. Not yet confirmed which edges the pairs sit on;
the merge's own test reads the planar faces either side of
them as one.

## Reach

Against main: refused → refused (`CurvedFace` → `ResultInvalid`).
Against the branch before it took main: built → refused, on the subtraction with the held
operand second, in
`a_pierce_held_in_a_curved_face::a_cylinder_wall_holding_the_pierce_builds_in_every_op_and_order`
and `::a_wall_the_ruling_pierces_twice_builds_in_every_op_and_order`
(pinned by `every_op`'s `unmerged` run set).

## Owed

Run the output merge after the parting, or have the parting merge what it
leaves mergeable, with lineage for the faces it kills. Then drop the
`unmerged` run set.

## 2026-12-07 — the cause, confirmed

The pairs are curved, not planar. Read with `merge_faces::unmerged_pairs`
after `finish_output`, after the carry and after `part_riders`, over
the plate less the joined pair (three turns, both join orders): none
after the merge or the carry; two after the parting in every run,
both on the rod's own wall seams (`x = 1.9` and `x = 1.1` at `y = 1`,
`z` from `0.5` to `1`), e.g. `EdgeKey(21v3)` between `FaceKey(12v5)`
and `FaceKey(14v1)`, cylinder both sides. Before the parting the
pocket's wall is a whole ring round the rod's axis, which the merge
keeps in pieces (a run that would close its period is skipped).
`part_riders` divides the wall along the square's edge on the ruling
(`Parted::divided`), opening the ring with two coincident edges; the
pieces are then an open band the merge glues into one face.

The fix runs the output stage's merge and join again after the
parting (`ops.rs` `merge_after_parting`), at both doors that part.

## 2026-12-07 — closed by PR 8682

The Boolean runs its output stage's merge and join again after the parting (`ops.rs` `merge_after_parting`) at both doors that part, so its output's faces are maximal again. The records are re-landed on the merge's lineage with their citations, and the parting's own row is re-read onto the kept face, which lies on the same carrier; a kill that would change a cell's kind refuses `JoinDesync`. The `unmerged` run set is gone: both subtractions build at three ε, pinned by `live_records` (records and rows name live cells; the parted pair is recorded edge to edge). Two arms no row reaches are filed as `the-merge-after-the-parting-has-arms-no-row-reaches` (P2), and the slivers' merge order as `the-slivers-merge-runs-after-the-output-merge` (P3). The re-read retires when `heldrecords/spell-parting` spells the parting's row in input cells. (HELDRECORDS orchestrator)
