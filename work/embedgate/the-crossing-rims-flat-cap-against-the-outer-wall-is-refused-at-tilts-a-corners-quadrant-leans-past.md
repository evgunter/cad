---
id: the-crossing-rims-flat-cap-against-the-outer-wall-is-refused-at-tilts-a-corners-quadrant-leans-past
kind: issue
title: A union of two rods whose rims cross on their common ruling is refused at the flat cap against the outer wall, where the two stand closer than a corner's quadrant leans
status: open
opened: 2026-12-28
priority: P2
cost: M
---

## Finding

`A ∪ B` of the crossing rims (`rims` in
`crates/sweep/tests/sheets_part_on_slanted_rims.rs`): rods of radius 1 and 2
tangent inside along a ruling, each cut by a plane through one point of it, tilted
`t_a` and `t_b`. The body is valid by where its walls stand
(`walls_either_side_of_bs_cut`). `clearance::embedded` refuses it
`Uncertified { Vertex, Departure }`, at a plane cap against the outer rod's wall:

| Tilts | Found by |
|---|---|
| (0, 0.004), (0, 0.05), cap 1v5 against wall 8v7 | the reviews of PR 12038, with its reading on or off |
| (0.45, 0.5), (0.5, 0.45) | the crossing rims' row, `no_body_at_the_crossing_rims_is_told_it_crosses` |

At the last two the cap and the wall are 0.05 rad apart at the vertex. A plane's
corner beside a curved edge is presented as a quadrant whose axis leans 1/16 past
the edge's tangent, so it leaves the wall on the far side in a cell of any size.
That is the reflex-corner lane's trace. The other two are not traced.

**(0, 1.3) is refused for another pair**, with the same arm: 8v7 and 11v1, both
planes, and both in the plane of the outer rod's cut. They share the vertex 13v1
alone, so it is two pieces of one cap at a vertex. Not traced.

## Where it is being read

The reflex-corner lane has a second reading that leans less
(`embedgate/leaner-corner`), and reports both of the last two pairs embedded with
it. It has not been asked at the tilts with `A` cut flat.

**Done when** the unions here are embedded, or each is refused for a cause named
here.
