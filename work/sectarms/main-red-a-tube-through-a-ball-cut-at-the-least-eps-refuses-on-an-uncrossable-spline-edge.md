---
id: main-red-a-tube-through-a-ball-cut-at-the-least-eps-refuses-on-an-uncrossable-spline-edge
kind: issue
title: Main red: a ball less the tube through it refuses its tier 3 at 1.37e-12, on an uncrossable spline edge
status: closed
opened: 2026-12-25
closed: 2026-12-25
branch: sectarms/guard-two-implicit-faces
priority: P1
cost: M
---

`sweep::all a_closed_conic_in_the_partners_face::a_tube_through_a_ball_across_its_wrap_edge_builds_every_op`
(slow set, `crates/sweep/tests/a_closed_conic_in_the_partners_face.rs:2156`)
fails at main's least ε, 1.37e-12, on clean main `fddb81423c`. Read by the
lane of PR 10298, whose head answers the same.

One op of the six fails, `A ∖ B`, with one finding of tier 3:
`Pieces(Probe { EdgeCarrierUnsupported, Uncrossable, carrier: Spline })`.
The other five build at their volume.

**Not traced:** since which merge, and at which edge. At 1e-9 and 1e-6 the
row was not in question here. The closed row
[point-in-solid-refuses-a-sphere-face-bounded-by-a-spline-chord](../inside/point-in-solid-refuses-a-sphere-face-bounded-by-a-spline-chord.md)
(PR 7755) says that every op of it passes, so this is a loss since.

**Done when** all six ops pass at the three ε, with the cause named.

## 2026-12-25: closed

The cause is `a-marched-edge-of-more-spans-than-the-piece-budget-is-read-by-no-point-query`'s: the
edge has more knot spans than one walk's piece budget, and the walk counted
them. The row passes at 1.37e-12, 1e-9 and 1e-6 with that fixed.
