---
id: a-rays-walk-past-a-spline-edge-forgets-the-reach-that-parts-its-members
kind: issue
title: A ray read clear of a spline edge over a box forgets the reach that parts its members, and the box certifies
status: closed
opened: 2026-12-26
closed: 2026-12-26
pr: 11018
priority: P1
cost: E
---

`solid_contain::curved_edges::passes` (`crates/topo/src/solid_contain/curved_edges.rs`)
asks first whether the ray's point is clear of the edge's carrier. On a carrier with
no closed-form distance, a spline's among them, the walk answers, inside a
`k_stats::step` that keeps nothing. The walk leaves on the record the reach that
some members of a box stop at (`Curve3::walk_kept`, `OneSided::answers_among`), and
the step drops it. So the box answers clear, and a member reads the ray where it
comes nearest and marks the edge.

**It certifies wrongly, and is reached** (second review of PR 11234). A straight
spline whose length is about a power of two times ε and moves with the box, the
point 10.2 to 10.95 ε off it. At ε 1e-9, 188 of 300 boxes answered, all of them
over a member that reads the edge met at a gap nothing placed, and 90 with their
middle member's record. No body is shown to come out wrong. Main has the same arm.

The row that shows it is `rv2_rows::the_walks_arm_over_a_box`, in `curved_edges.rs`
at `6e67914614b` (branch `attempts/review-one-sided-door-2`).

**Cured by PR 11018.** The seed's reading keeps what the walk leaves
(`curved_edges::seed_is_past`). The draw is
`curved_edges::approach_rows::a_splines_walk_past_its_members_stop_is_left_open`,
green at the three ε, and red with either the walk's reach or the seed's keeping
of it taken out.
