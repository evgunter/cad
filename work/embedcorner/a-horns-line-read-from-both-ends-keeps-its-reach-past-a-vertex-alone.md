---
id: a-horns-line-read-from-both-ends-keeps-its-reach-past-a-vertex-alone
kind: issue
title: A plane horn at a vertex shared alone, read only in its face's root cell, holds its line's far corner in reach and keeps its reach past the vertex, so a coplanar sector beside it is parted by no separator at Interval and the gate refuses the union
status: closed
opened: 2026-12-17
priority: P1
cost: E
closed: 2026-12-20
---

Found by `embedcorner/sectors-at-a-vertex` (PR 9515), measuring its
body row
`rest_nested_strut::a_horn_and_a_sector_at_a_fillets_joint_are_parted_in_every_pose`.

## What

`present_plane_corner` cuts a plane line corner's reach at a vertex `V`
shared alone, to the quadrant at `V` on its line `E`'s side, where:
- (1) the corner's curve `O` leaves `V` forward along the line;
- (2) no wall is beside;
- (3) `corner_reach` reads no second corner (`second` is `None`).

Then a horn is read as its quadrant at `V`, and the wedges' plane parts
a coplanar sector beside it.

The body: the union of the filleted block `[−1, 1] × [−1, 1.5]`
(fillets of radius 0.1) and the prism resting on it. At the left joint
`(−1, 1.4, 1)` the horn is face `11v5`, its line running from the joint
to `(−1, 1.4707…, 1)`; the sector is `9v3`.

At `Interval`, as built and a hundred units out, guard (3) fails, and
the trace shows why (runs 50490840533 on main, 50509200659 on main
merged with the at-rest gate). The horn is read at the joint `18v1` in
one cell only, 136 times on main and 68 on the gate:
`u (−1.0000000000000013, −0.9707…) × v (1.3999…, 1.4707…)`, affine
`x = (−2.5e−14, 1.0000000000001075)`. That is the face's **root cell**.
It holds the horn's line whole, so the line's far end `V′` is a corner
of the cell, in reach. So `second` is `Some(13v3)` and no cut is made.
The walk halves only the partner `9v3`, to the depth floor, and never
the horn's cell. The horn stays `Through(YLo, …)`, and the pair refuses
`Uncertified { a: 9v3, b: 11v5, shared: Vertex(18v1), arm: Departure }`.
The other joint reads the same way (`18v1` at `17v1`, its line arriving
at the joint).

In the turned pose the same root cell reads the same way, but the walk
halves the horn's cell once (`v` to `1.4353…`, `x = (−2.9e−13,
0.5000000000004)`). There `second` is `None`, the cut is made and the
body is embedded. At `f64` the root cell's `x` reaches only to the
line's far end, which `f64` judges out of reach.

On main the door refuses the body. On the at-rest gate the union itself
refuses, `ResultInvalid { NotFinished { EmbeddingUncertified { … } } }`
at the same pair, joint and arm. That is a valid union of two plain
prisms refused at the gate, in the pose it is built in: the shape of
the P1 gate-landing witness
`rest_nested_strut::a_pinch_apex_meeting_one_vertex_builds_in_either_order`
on a block with no notch.

## Where to look

Two remainders, either of which would let this body through.

**Guard (3) with a far corner in reach.** The far corner's edge `O′`
is decided only off the line: rising in `y` within `R`
(`FarCorner::leaves`). It is not decided against the vertex's line
`x = vx`. A test that `O′` lies strictly past `x = vx`, on `E`'s side,
wherever it is in `R` (`wall_past` on `Side::XLo` / `XHi` at `vx`, the
test `walls_read` runs for the line) would make the cut sound with a
far corner. The same test over the walls beside would relax guard (2)
too.

That test refuses no valid face that passes guards (1) and (2), so it
is a guard of form. Suppose `O′` reaches past `x = vx` in `R`, away from
`E`. Its run in `R` from `V′` rises, so it crosses the line `x = vx` at
some height `h > 0`. Its part from `V′` to there, `E`, and the segment
of `x = vx` from `V` up to `h` bound a region `Q` inside `R`, below
`h`. `O` leaves `V` into `Q`. It can leave `Q` only by crossing `E` or
`O′`, which a valid face does not do, or across the segment, backward,
which guard (1) refuses. So `O` ends inside `Q`, at its far end `F` in
`R`. If `F` is `O′`'s far end too, it lies on `O′` past the crossing,
above `h`, so outside `Q`. Otherwise the face's next edge at `F` is in
reach, a wall beside, which guard (2) refuses. Either way there is a
contradiction.

**The walk never halves the horn's cell as built.** A pair refused at a
vertex because one face is read through it in a cell that holds its
far corner would be decided one halving later, as the turned pose
shows. Which cell the walk splits is EMBEDWALK's (`clearance.rs`). The
first remainder is the narrower fix and is this slate's.

Pinned: the body row's `Interval` cells as built and a hundred units
out, `Uncertified` at a joint by the departure. On the gate's merge of
main those two cells refuse inside the union and read as no pin.

PR 9617 (`embedcorner/horns-tip-to-tip`) parts this witness on its own
too: with this row's cut put back to its absence guards on main merged
with 9617, both `Interval` cells are `Embedded` (probe run
50575420070); with both changes off they refuse as above (run
50573098012), and with 9617's tied-corner change off they are
`Embedded` by the cut alone (run 50573073800).
