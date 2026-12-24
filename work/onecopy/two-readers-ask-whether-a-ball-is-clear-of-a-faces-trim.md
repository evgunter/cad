---
id: two-readers-ask-whether-a-ball-is-clear-of-a-faces-trim
kind: issue
title: Whether a ball is clear of every edge and vertex of a face is asked by two bodies, the cell region's and the face reading's
status: open
opened: 2026-12-24
priority: P2
cost: M
---

**Two bodies ask one question**: is every edge and vertex of a face's trim
decided clear of a ball?

- `cell_region::clear_of_boundary` (`crates/topo/src/cell_region.rs`), by
  `Ball::clear_of_point` and `Ball::clear_of_edge`: the trim lifted once to
  `Interval` (`lift_boundary`), an edge by `containment::held_arc_floor`, each
  stop past the error that its reader gives (`stop_clear`: its certified error,
  or the band). The sweep's cells, a set about a piece and
  `injective::Local::of` ask it.
- `ball_clear_at` (`crates/topo/src/boolean/face_reading.rs`), by
  `carrier_touch::edge_clear_of_ball` and `gap_clears`: the body's own members
  at its scalar, an edge by its box and then by
  `containment::arc_distance_floor`, always at the band.
  `ball_clear_of_boundary` and `run_clear_of_boundary` ask it.

Both edge readings are one floor (`containment::arc_floor`), the second taking
its cover afresh for each ask.

**What differs, and has to be settled first.** The second runs at any deciding
scalar and not only where the trim lifts; it hands a refusal on for a member
with no certified carrier, where the first answers not clear; it has the box
reject in front; and it counts on rows of its own. It also asks more: that the
radius is under the carrier's reach (`FaceReadingRead::BallInReach`).

**What it asks for.** One body for a member against a ball, the error and the
row its arguments, or the reason why the two stay apart, said at both.

Found by PR 10325's review (its Style 1), by reading; no wrong answer is known.
