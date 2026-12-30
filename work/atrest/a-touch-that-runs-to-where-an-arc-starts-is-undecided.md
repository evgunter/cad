---
id: a-touch-that-runs-to-where-an-arc-starts-is-undecided
kind: issue
title: Two parts that touch along an edge that ends where a flat face's arc starts, over that end, give six findings
status: open
opened: 2026-12-29
priority: P1
cost: M
---

A plate `4 × 3 × 1` has the upright corner at `(4, 0)` rounded by 0.25, so the
straight part of its side `x = 4` starts at `y = 0.25`. A block over
`[4, 5] × [-1, 1]` stands beside that side with its foot on the plane of the
plate's top. Without the rounding the check is silent, with three rows. With it
there are none, and six findings, as drawn and turned. Held by
`crates/editor-core/tests/parts_beside_a_plate_with_an_arc.rs`
`a_touch_that_runs_to_where_the_arc_starts_stays_loud`.

The two parts touch along `x = 4` from `y = 0.25` to `y = 1`, and the arc starts
at `y = 0.25`, inside the block's edge. It is loud, so nothing wrong is
certified.

## Where it gives up

Traced on the scene above (2026-12-30). Of the six findings, three are the touch
itself with no record (two vertices on edges and the run of the two edges), and
three are pairs that nothing reads. No pair of flat faces is among them: the
region door and `census::in_plane` `arcs_in_sight` answer for those.

1. **The round wall against each plane of the block that passes through the
   arc's end**, here the block's foot and its near side. The wall is a quarter
   of a cylinder that meets both planes at its own straight edge, or at that
   edge's end, and lies on one side of each. Arm 1
   (`crates/topo/src/census.rs:17232` `backstop_face_proximity`, its question at
   17447) asks for a direction, a seat between, the pair's own reading
   (`crates/topo/src/census/face_pair.rs:72` `faces_apart`) and a touch beside,
   and each wants a gap or a seat. `arcs_in_sight`
   (`crates/topo/src/census/in_plane.rs:240`) is asked of two flat faces alone.
   A flat side of the block that starts at the arc's end is a third such plane.
2. **The corner at the arc's end.** `FaceSector::cleared`
   (`crates/topo/src/link.rs:3580`) reads a corner of a flat face with an arc
   where both its edges are straight, by `cleared_corner` (4535). At the arc's
   end one is not, and it returns `CurvedUnread::Unreadable` (at 3661). The
   plate's round wall there is no flat face either, and `Link::planar_of`
   refuses the same. So the touch is unread between the two solids. That is the
   finding of the pair of solids, and it is also why the seat of a level block
   stays unconfirmed (`two faces lying against each other`).

What the finding says of cause 1 is that "a curved face of one is within reach
of the other" (`census.rs:13476`). The sentence is one for every such pair, so
where a pair of two flat faces is left it says the same, and no face of the two
is curved. It said so before PR 12236 too.

## The scenes, on the merge of PR 12236 with PR 11556

"Before" is main with PR 11556 and without PR 12236. Before both, the reviews
counted 10, 11 and 14 for the three level ones. Two scenes are left for another
cause, named beside them.

| scene | before | now | what is left |
|---|---|---|---|
| a block beside, its foot on the top's plane, over the rounded end | 9 | 6 | 1 twice, 2, and the touch |
| a block level with the plate, starting where the arc ends | 5 | 5 | 1 three times, 2, and the seat |
| a block level with the plate, along the whole rounded side | 4 | 4 | 1 twice, 2, and the seat |
| two rounded plates side by side | 4 | 4 | as the one above |
| a thin block below the top, over the arc's end | 4 | 4 | 1 and 2 |
| a half round, its flat side to the plate, foot on the top's plane | 9 | 6 | 1 and 2 |
| a half round, its flat side against a plate, level | 2 | 2 | the seat, and "every corner of one lies on the other's boundary": not this row |
| a post tangent to a plate's side, level | 14 | 10 | a tangency inside a round wall: not this row |

Every touch along a side whose end is where a rounding starts is in it, with the
arc on either part, so most parts with rounded upright edges that stand side by
side are.

## What a mend has to prove

- **For the wall.** That where a plane has the whole wall on one side, within
  the band, all of the wall that is within the band of the plane is near the
  wall's own straight edge there, which the sweeps read against the other face
  and its boundary. A quarter round tangent to the plane, as the near side is to
  this one, leaves it at no slope: it is in the band of the plane as far as
  `√(2rz)` from the edge, so an edge of the other part may touch the inside of
  the round there, and no sweep asks an edge against the inside of a round face.
  `census/seat_between.rs` asks for a slope for that reason, and does not read
  this wall. So the proof has to say where the other face is too: here it ends
  at the plane's own line, or starts at the arc's end. A wall that meets the
  plane square, as the block's foot does here, has the slope.
- **For the corner.** That a sector bounded by a line and an arc is the face's
  own inside a ball where the arc's bend is bounded, and that the arc parts from
  its tangent there on a known side by no more than the reading allows. The
  arc's own round wall is in the link too, tangent to the flat wall it runs on
  from, and its sector is read with the same bound. `Link::tangent_of`
  (`census.rs`, the self-touch reading) has the tangent cones and their second
  order for one solid's link, and the two solids' reading has not.
- **Both, or the scene stays loud**: with either alone the count goes down and
  no scene goes quiet.
- **That nothing goes silent.** The near neighbours to hold: the block 3 and 30
  bands into the arc, into the side, and off each; the block's edge touching the
  inside of the round a hair from its end; a block whose corner is inside the
  sliver between the arc and its tangent. `a_touch_that_runs_to_where_the_arc_starts_stays_loud`
  is the row that turns over.
