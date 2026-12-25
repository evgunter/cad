---
id: a-face-or-edge-a-ray-meets-past-its-counts-turn-still-sets-the-ray-aside
kind: issue
title: a face or edge a ray meets past its count's turn still sets the ray aside
status: open
opened: 2026-12-24
priority: P2
cost: M
---


## The finding

A solid ray reads a vertex and an edge's end only where its count reaches
them (`ray_walk::Crossings::first_count_as`, `solid_contain::Waiting`).
Three other readings of the same walk are still taken for the whole ray
before anything is counted. An undecided one of the first two sets the ray
aside wherever along it it lies, and one of the third stays on the record
beside an answer:

- **the in-face reading of a planar face no edge is met at**:
  `solid_contain::ray_crossings` asks `crosses_by_turn`, or
  `point_in_face`, of every crossed plane, and hands an undecided one up
  with `?`;
- **the gap of an edge whose closest point is inside both its ends**:
  `solid_contain::edge_meets` hands an unplaced gap up through
  `edge_gap::set_aside`;
- **where a curved edge, or a line edge beside a curved face, ends**:
  `curved_edges::passes` reads in one step whether the ray meets the edge
  and whether it passes in band of its end (`Span::read`). The mark at the
  end matters only where the count reaches it, and its reading is on the
  record either way. `sweep`'s
  `a_corner_of_two_arcs_undecided_past_the_counts_turn_is_on_no_record`
  pins that reading on a leaf whose witness has none.

The second can also part a box from a member, by reading: over a box an
edge not shown inside its end waits, and is not asked its gap where the
count turns first; a member shown inside is asked it, and a gap nothing
places (a ray nearly along the edge) sets that member's ray aside. The box
then answers beside a ray that refuses at a member. None was drawn:
`topo`'s `a_side_read_over_a_box_is_every_members` counts such members, and
aims few rays that near an edge's line.

**Such a member loses that ray and not its answer** (2026-12-25, by
reading). `side_off_rays` hands the schedule's rays to `ray_walk::walk` in
turn, and `edge_gap::set_aside` ends one ray alone. The record holds the
side under the question's name whichever ray found it, so where a later
ray answers alike, the member's record is the box's. The member refuses as a whole
only where every ray of the schedule ends so, and only that would be a
certificate over a refusing member.

An aimed look did not show the case either way: at ε = 1e-9, rays leaning
1e-8 to 2e-7 off an L's edge, 6ε to 12ε beside it and passing it 0.95 to 0.99
along, over boxes of its height 2ε to 20ε wide either way. In none of the
9,600 poses did the box's first ray answer with nothing left open.

So a ray whose first crossing decides the side is lost to a face or an edge
behind the body. No answer is wrong by it. A leaf can lose a ray that a
narrower one keeps, and split for it.

## Measured (attempts/on-demand, 2026-12-24)

An instrument, not kept: a unit brick in random turns, its top over
`1 ± 0.02`, aimed rays (`side_reader::aimed_ray`) in random directions
through points within 0.06 of a top corner. Of 320 rays with the read door
shut, 187 were set aside on `SideAtInfinityRead::Winding` and 52 on `Edge`.
Of 280 with it open, 21 and 64. How many of those lay past the count's
turn was not measured.

## What a fix has to settle

- A face's crossing can wait as a mark does: its place on the ray is
  known before its in-face reading, and the count's argument covers a place
  that reads as a crossing. A curved face's root already keeps its
  undecided reading as a mark at the root, so the two arms differ today.
- An edge's gap cannot wait alone. An edge met stands for its faces'
  crossings, so both faces' crossings and the edge would wait together.
- A curved edge's end can wait once its reading comes in two: whether the
  edge is met, which its faces' crossings rest on, and the place at its end.
- **An `f64` answer can move**: a ray that a fault past the turn sets
  aside today would answer, and `RayFault::Blocked` or `Fatal` past the
  turn would no longer be met. Each new answer is by a definite count, so
  a refusal can become an answer. Which side a query reads should not
  change, and the unit has to check it.
