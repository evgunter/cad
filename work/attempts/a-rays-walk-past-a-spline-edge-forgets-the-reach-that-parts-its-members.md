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
(`curved_edges::past_the_edge`). The draw is
`curved_edges::approach_rows::a_splines_walk_past_its_members_stop_is_left_open`,
green at the three ε, and red with either the walk's reach or the seed's keeping
of it taken out.

## A searched foot does the same, rarely (review of PR 11851, 2026-12-27)

On a copy of `passes` with main's form, 6 of 20,000 boxes about a spiric's edge at
`Interval`, and 1 of 1,500 about an ellipse's at `Sym`, read clear and leave
nothing over a member that is not clear. Both feet are one number, searched from the
box's middle. Why the first reading leaves nothing there was not looked into. The draw is
`straddle_rows::a_box_clear_of_an_edge_with_nothing_left_holds_only_clear_members`
in `curved_edges.rs`,
which at 6,000 boxes a kind finds 2 more about a spiric and none about the other three.

**Cured by PR 11018.** Main's alternate feet stopped short of the place where the
ray passes nearest, and where they stopped went by the seed. The search that
replaces them settles at that place or refuses, from the box's middle and both its
ends. Over 33 members of each box, at ε 1e-9: of 20,000 spiric boxes at `Interval`
main reads 9 clear with nothing left over a member that is not, and of 8,000 ellipse
boxes at `Sym` 6. The search reads none so on the same draws, and none with the
distance left either, where main has hundreds.
