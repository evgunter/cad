---
id: a-fan-laid-from-a-faces-first-vertex-runs-along-the-other-parts-edge
kind: issue
title: A touch inside a flat face, a hair from its edge, is read in band where the fan's first ray happens to run along the other part's edge
status: open
opened: 2026-12-30
priority: P3
cost: E
---

Found by a review of PR 12236 (its random scene 3757), traced there. At a
tolerance of 1e-6.

**The scene.** An L, `(0, 0) (2, 0) (2, 0.75) (0.75, 0.75) (0.75, 2) (0, 2)`, one
high, so its wall `x = 0` is `2 × 1`. A plate `1.5 × 1.25 × 0.5` with a round
hole of radius 0.125 through its middle stands on its long side beside that
wall: it covers `x` from -1.5 to 0, `y` from 1.7503 to 2.2503 and `z` from
-0.25003 to 0.99997. So the two rest on `x = 0`, and the plate's corner at
`(0, 1.7503, 0.99997)` is inside the L's wall, thirty tolerances below its top.

Main has the seat on record and finds nothing. With PR 12236 there are two
findings and no record: the seat is unrecorded, and the solids "touch where a
face of one, seen from the touch, has corners or edges too nearly in line to
trace". Without the plate's hole it is on record in both, since that corner is
then not asked. The answer is loud and not wrong.

**Why.** The corner's flat face with the hole is read since PR 12236, where it
was unreadable before. What is in band is the other part's wall, a plain
polygon, in both of its two readings (`Faces::in_turn`):

- **The part that the point sees** (`face_piece`,
  `crates/topo/src/link.rs:1992`): the wall's top edge is thirty tolerances off,
  and does not place about a ray.
- **The whole sector** (`cleared_fan`): for a point inside a face the fan is laid
  from the direction of the face's first vertex, for want of any other. That
  vertex is far along the top edge, so the fan's opposite ray runs along it too,
  and passes the plate's own top edge at 8.6 tolerances over its half metre. A
  ray in band of a wedge's bound is refused by `Link::cut_at`.

The second is an accident of where the fan starts. Any start is as good a fan,
so one that is refused could be laid again a part of a wedge on, as another
attempt of the one question. It would change what polygons answer, which is why
PR 12236 left it. The band of a fan's start that is in the way is a few parts in
a hundred thousand of a turn here, so two starts are enough unless a third edge
is in the way of the second.

**How often.** One scene of the review's random ones, all of that kind drawn with
a corner thirty or three hundred tolerances off a lattice.

**Two more, not traced.** At 1e-9, two scenes of 1,500 with a corner thirty
tolerances off a lattice lose the seat from the record against main, and go from
one finding to three. They were loud on main, for a flat pair that it does not
read. In both the two faces on one plane now say that whether their insides meet
is undecided, and a touch is in band at the same line of `face_piece`.

- A block `1.5 × 1.5 × 0.5`, and a slab with a round hole beside it: the outline
  `1.5 × 2` with a hole of radius 0.5 about `(0.75, 1)`, 0.75 high, turned by a
  quarter and set at `(0, -1.49999997, 0)`.
- A `2 × 2` plate with a hole that has one rounded corner, and a block with a half
  round of bulge 0.5 cut into its bottom side, on end against the plate's side
  and `3e-8` off flush.
