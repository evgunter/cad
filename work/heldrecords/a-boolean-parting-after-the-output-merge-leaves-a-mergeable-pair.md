---
id: a-boolean-parting-after-the-output-merge-leaves-a-mergeable-pair
kind: issue
title: The Boolean's parting of an edge lying in a curved face runs after the output merge and leaves a mergeable planar pair that check 12 refuses
status: open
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
