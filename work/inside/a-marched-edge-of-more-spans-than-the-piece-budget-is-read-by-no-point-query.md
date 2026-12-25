---
id: a-marched-edge-of-more-spans-than-the-piece-budget-is-read-by-no-point-query
kind: issue
title: A marched edge of more spans than the piece budget is read by no point query, so at 1e-12 a body it bounds stops at the piece sort
status: closed
opened: 2026-12-24
closed: 2026-12-25
branch: sectarms/guard-two-implicit-faces
priority: P1
cost: M
refs: [point-in-solid-refuses-a-torus-face-bounded-by-a-spline-chord, main-red-the-torus-square-lever-meets-an-uncrossable-spline-ring-at-1e-12]
---

Found by `sectarms/guard-two-implicit-faces` (PR 10298) at ε 1e-12, on
`crates/sweep/tests/germ_tilted_rod.rs`.

## What

`PiecedArc::contact` (`crates/topo/src/pieced_arc.rs`, `pieces_contact`)
places a point against a spline edge by walking the edge's pieces, starting
from one for each span (`SplineArc::roots`), within
`geom_core::bisect::PIECE_BUDGET`, 4 096 pieces. An edge of more spans than
that spends the budget before each has been read once. The walk then ends
`Exhausted`, read as `ArcRefusal::Unsettled`, and the region door answers
`Uncrossable { carrier: Spline }`: for every point but one at an end of the
edge, however far off it stands.

**No predicate decides it and there is no margin**: the refusal is the
budget's. It names a point "within reach of that edge" and says to test one
farther off, which does not help.

## Measured

The half donut (ring 2, tube 0.5) and the rod of `germ_tilted_rod.rs`
(radius 0.15, its axis through (1.8, 0, 0)), traced at 1e-12:

| pose | body | edge | spans |
|---|---|---|---|
| tilt 0.7, spins 0 and 1.57 | `c ∖ h`, `h ∪ c` | the torus wall's section with the rod's | 4 494 or 5 543 |
| tilt 0.5, spin 2.5 | `c ∖ h` | the same | 4 494 or 5 543 |

The trace printed the count and not the pose beside it. All 283 walks that
ran out, at the three poses, were on an edge of one of the two counts. One
of the points stood at (−2.48, 0.13, 0.12), over 4 m from the edge.

What it stops, each typed:

- `c ∖ h` builds and stops at the piece sort, `Pieces(Probe { source:
  EdgeCarrierUnsupported { cause: Uncrossable { carrier: Spline } } })`, at
  tilt 0.5, spins 0, 0.5, 1 and 2.5, and at tilt 0.7, spins 0 and π/2;
- `point_in_solid` on the built bodies: on `h ∪ c` at the same poses but
  spin 2.5, probes 0, 1 and 2 of the row's five, and on `h ∩ c`, `c ∩ h` and
  `h ∖ c` at tilt 0.5, spin 1.

At tilt 0.6 every point is answered, and at ε 1e-6 and 1e-9 at every tilt.
The spans grow as ε falls, so a long enough section meets this at a wider ε
too. `finest` in that file lists each by name, so a fix turns it red.

`main-red-the-torus-square-lever-meets-an-uncrossable-spline-ring-at-1e-12`
refuses in the same words. That it has the same cause is a guess.

## Done when

- A point query on an edge reads it whatever its count of spans: for
  instance a budget counted over the halvings and not the roots, or the
  spans walked under a tree of boxes, which would also make the far points
  cheap.
- The lists in `germ_tilted_rod.rs` are empty, each probe held to its
  answer.

## 2026-12-25: a tube through a ball, by ε and by size

`a_closed_conic_in_the_partners_face::a_tube_through_a_ball_across_its_wrap_edge_builds_every_op`,
tube ∖ ball, on main `de43b1b8c9`. The edge is the section of the tube's wall
with the ball, one of two loops, a cubic of `spans` knot spans.

| ε | size | spans | main |
|---|---|---|---|
| 1e-9 | 1 | 1 134 | builds |
| 1e-10 | 1 | 2 016 | builds |
| 1e-11 | 1 | 3 585 | builds |
| 5e-12 | 1 | 4 264 | refuses |
| 2e-12 | 1 | 5 361 | refuses |
| 1.37e-12 | 1 | 5 893 | refuses |
| 1e-9 | 20 | 2 398 | builds |
| 1e-9 | 50 | 3 015 | builds |
| 1e-9 | 100 | 3 585 | builds |

The spans grow about as the fourth root of size over ε, so at 1e-9 the pose
would refuse from about 170 times its size, a tube of radius 85 m. That is
extrapolated. At a hundredth of its size it builds at 1.37e-12.

**The rule**: the pieces a walk starts from are its input, and its budget
counts what it reads past them (`geom_core::bisect::Budget::past`).

**It was the cause of three other refusals**, each answered at 1.37e-12 with
the rule in: `main-red-the-torus-square-lever-meets-an-uncrossable-spline-ring-at-1e-12`,
`a-tilted-plane-against-a-donut-refuses-ring-homing-uncrossable-at-1e-12`
(its 45° rows) and
`main-red-a-tube-through-a-ball-cut-at-the-least-eps-refuses-on-an-uncrossable-spline-edge`.
