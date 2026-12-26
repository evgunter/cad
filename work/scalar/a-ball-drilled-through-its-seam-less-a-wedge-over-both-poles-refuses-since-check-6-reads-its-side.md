---
id: a-ball-drilled-through-its-seam-less-a-wedge-over-both-poles-refuses-since-check-6-reads-its-side
kind: issue
title: A ball with a hole across its seam, less a wedge over both poles, refuses since PR 11204: its boundary passes both poles more than once
status: open
opened: 2026-12-26
priority: P0
cost: M
---


## What a user meets

A ball of radius 1, one full revolve, with a round hole in its side at the
azimuth of the revolve's seam, less a 20 degree wedge from the axis past both
poles, at azimuth 23 to 43, clear of seam and hole. It refuses:

> the Boolean's result is not a finished body, so no body is returned: which
> side of a curved face its boundary encloses cannot be read: its boundary
> passes both poles of its surface, and is not shown to pass each of them just
> once

It built, with a valid result, before main took PR 11204 (`52e0efbb362`). P0: a
regression on a simple shape. A revolve puts its seam in its sketch plane, so a
hole drawn along that plane is what meets it.

## Measured

`f64`, the default ε, on main `6761066bee0`. The hole is a round radial peg of
radius 0.1 at height 0.36, from radius 0.2 out; the wedge a prism of radius 3
over heights -2 to 2.

| Hole at | Ball less wedge | Wedge less ball | Ball ∩ wedge | Ball ∪ wedge |
|---|---|---|---|---|
| azimuth 0, on the seam | refuses | 5.923667512 | 0.232695068 | refuses |
| azimuth 100 | 3.933143955 | 5.923652013 | 0.232710567 | 10.089506535 |

A hole of radius 0.2 on the seam, less a wedge of 90 degrees at azimuth 90,
builds.

Five scenes of the review of PR 11306 changed so between two merges of main,
15 results in all, and plain main refuses the same 15. Of one the result had
been: ball less wedge 3.933173461, `validate_geometric` and
`validate_pseudomanifold` clean (`ball1_balld_20_mirror@23` of `gen5.py ball 60
1`, `review-probes/ball-wedge-11306/` on
`doors/lists-keep-their-entries-review`).

## The cause, by reading

The face that is left still has what the hole leaves of the seam, two edges that
it has on both sides, each from a pole to the hole. So its one loop passes each
pole twice: along the wedge's sides, and up and back along the seam. PR 11204's
check reads the side of a loop that passes both poles only where it passes each
once (`CurvedSideWhy::BothPoles`, `crates/topo/src/spline_trim.rs`).

An edge that a face has on both sides bounds no area, so the side can be read
off the loop without it.

## Done when

The first row of the table builds in every op, with the second row's volumes but
for the hole's own share.

## Read 2026-12-26 (nothing run)

Where the refusal is made: `face_side` (`crates/topo/src/spline_trim.rs`)
answers `BothPoles` for any face whose loops pass both poles and that has
exactly one area loop. `passes_both_poles` keeps one flag a pole, so nothing
there counts how often a pole is passed, nor asks whether an edge is on both
sides of the face. With two loops or more the side is read and then held to
`one_outline`. That fits the table: a hole off the seam is likely a loop of
its own, and a hole on the seam is joined to the outline by the seam's two
edges. So dropping the edges that the face has on both sides has to come
before `face_side` counts its loops, and it then likely leaves two loops here.
`chart_side`, which calls `face_side`, is the last of three readings in
check 6's curved arm (`crates/topo/src/validate.rs`): it runs only where
neither the flattened loops nor the flux lane gave a side. So a loop passing
each pole once is likely sided by those, and a fix in either would do too.

## A second shape: one pole on a wall (PR 10689, 2026-12-26)

A ball with one pole on a wall and the other inside the host refuses the same,
in `∩` of both orders and `host ∖ ball`: the kept face reaches the inner pole
along the seam, and the section passes the other. All six operations built on
that branch before it took PR 11204. The simplest pose: the prism of
`sweep::test_support::loft_prism`, whose wall is `y = 1`, and a ball of radius
0.25 about `(-0.15, 0.8, 1)`, poled along `(0.6, 0.8, 0)`; the part past the
wall is a cap of height 0.05. It is the row
`a_ball_with_one_pole_on_a_flat_spline_wall_is_unread_where_its_face_keeps_the_other`
(`crates/sweep/tests/a_rod_through_a_lofted_wall.rs`), which goes red when it
builds and should then ask for all six. Two more poses are in
[[a-ball-with-one-pole-on-a-wall-refuses-where-its-face-keeps-the-other]].
Whoever cures `face_side` holds these with it.
