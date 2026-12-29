---
id: a-rays-walk-past-a-spline-edge-forgets-the-reach-that-parts-its-members
kind: issue
title: A ray read clear of a spline edge over a box forgets the reach that parts its members, and the box certifies
status: open
opened: 2026-12-26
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

**PR 11018 is the cure**: it replaces the function, and leaves the seed's reading
where it parts the members. Done when that row, or one like it, is green there.

## Read 2026-12-26 (nothing run)

Still so in this checkout: the `None` arm of `clear` in `curved_edges::passes`
keeps its `step(.., |_| true)`, with a *Not yet* comment that names this row.
The arm beside it, for a carrier with a closed-form `clearance`, already goes
through `one_sided(..)` and keeps its reading, so the walked carriers were taken to be
the only ones left. They are not:

## A searched foot does the same, rarely (review of PR 11851, 2026-12-27)

On a copy of `passes` with main's form, 6 of 20,000 boxes about a spiric's edge at
`Interval`, and 1 of 1,500 about an ellipse's at `Sym`, read clear and leave
nothing over a member that is not clear. Both feet are one number, searched from the
box's middle. Why the first reading leaves nothing there was not looked into. The draw is
`straddle_rows::a_box_clear_of_an_edge_with_nothing_left_holds_only_clear_members`
in `curved_edges.rs`,
which at 6,000 boxes a kind finds 2 more about a spiric and none about the other three.
