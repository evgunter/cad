---
id: one-reading-for-an-end-touching-a-boundary-edge
kind: issue
title: The parting reads an end touching the inside of a boundary edge in three places (rest_on_boundary, divide's resting vertices, crossing_named's end), and no test catches the resting piece choice
status: open
opened: 2026-12-07
priority: P2
cost: M
---


Found by the FULL review of PR 8688 (HELDRECORDS `rim-wrap`, 2026-12-07).

## The three sites (`crates/topo/src/boolean/slit.rs`)

- `rest_on_boundary`: an end a vertex-on-edge record puts inside an
  edge of the face's boundary. The edge is divided at the end's point,
  the record becomes vertex-vertex, and another vertex resting on that
  edge goes to the piece holding it (`Resting`, ordered by
  `parting_order`).
- `divide`'s resting half: the same placing of a vertex resting on an
  edge a division divides, over any number of crossings.
- `crossing_named`'s `EndOnBoundary`: an edge-edge record whose meeting
  is the rider's own end, which is the first site's configuration under
  another record kind (merged below).

Since PR 8688 the first two share `Resting`, `on_span`'s place,
`parting_order` and the refusal words (`Unplaced`, `AtACrossing`), but
not one routine. Unify them as one reading of "a vertex on an edge the
parting divides", which the third then reaches too.

## The pin owed (review finding M1)

No test sees `rest_on_boundary`'s piece choice: inverting it (`past`
naming the other piece) leaves every suite green, because no pose rests
two vertices on one boundary edge in one op that builds. The poses at
hand fail to build for other reasons: two arc keels of radius 2.2
revolved from the block's top edge `x = 2` (each ending inside the top
face) leave slits that tier 3 refuses (`TiedVertexUnread { CurveAlike }`).
The pose that would build is two straight V-keels (tetrahedra, apex line
in the top face `y = 1` of the block `[−2, 2] × [0, 1] × [−2, 2]`):
one from `(2, 1, 0)` to `(0, 1, 2)` and one from `(2, 1, −1)` to
`(−1, 1, 2)`, their end faces slanted inward so each apex touches the
side faces only at its end. Both rest on the edge `x = 2, y = 1` and on
`z = 2, y = 1`, subtracted in one op as one two-solid tool. There is no
polyhedron builder in the test support to make them, which is the cost
of this pin.

## 2026-12-07 — the N1 guard is unpinned too (PR 8688's delta review)

`rest_on_boundary` refuses `EndOnBoundary` where the edge it would divide is
a kept or minted edge of an earlier parting in the same `part_riders` run.
The delta review mutated that guard away (`if false && made.contains(&g)`)
and all 92 rows stayed green. That guard owes a pin as well; it needs a
fixture that parts twice in one run, with the second rider resting on the
first's kept edge. Leaving it unguarded costs the same fixture.

## Merged from a-crossing-at-a-riders-own-end-refuses-end-on-boundary (2026-12-24)

The third site. `crossing_named` reads the meeting with `meet`, and where it lies at the rider's own end (`Hit::End`, not `Hit::On`) it returns `EdgeInFaceGap::EndOnBoundary`. The same touch named by a vertex-on-edge record is rested on a vertex of the boundary and builds. No suite reached the arm when it was filed: every pose refusing `EndOnBoundary` in `a_closed_rider_lying_in_a_face`, `a_tube_ending_on_a_ball` and `pi_seam_and_kiss_through_the_boolean` carried a vertex-on-edge record. Owed with the unification: a pose whose carry records the touch edge-edge, which then rests the end as the other two do, or a pin of the refusal with why the record kind changes the answer.
