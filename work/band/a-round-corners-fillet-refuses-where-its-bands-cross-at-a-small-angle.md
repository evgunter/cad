---
id: a-round-corners-fillet-refuses-where-its-bands-cross-at-a-small-angle
kind: issue
title: "blend: at a corner with a round rim a fillet refuses where its two bands cross at a small angle: a rim within about 2° of tangent there, a size just under the largest, or a coarse tolerance"
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Two rolled bands at a corner with a round rim touch where their trims
cross on the face they share, and part from there as fast as the trims'
angle. Where they part too slowly for the tolerance the fillet refuses
`UnbuiltEnd::SeamUnread`, and the chamfer, whose bands cross at an angle all
along, builds. A user meets it three ways. Measured 2026-12-25 on an
L-shaped plate's run of a line, an arc of radius about 0.4 and a line, sizes
0.003, 0.02 and 0.1.

**A corner that is nearly tangent.** An arc drawn, or imported, a degree or
two off tangent to its line refuses the fillet at every size:

| ε | builds at all three sizes from | refuses at all three up to |
|---|---|---|
| 1e-9 | 0.035 rad (2°) off tangent | 0.02 rad (1.1°) |
| 2e-12 | 0.04 rad (2.3°) | 0.03 rad (1.7°) |

Within ε of touching, neither verb reads a crossing, and both refuse.

**A coarse ε.** At 1e-6 the refusals reach further out and in no order: at
size 0.1, 0.12 rad builds and 0.15 does not, 0.5 builds and 0.6 does not,
and the size 0.003 refuses at most angles. All those tried again at 1e-7
build. The half disc and the other outlines of
`crates/sweep/tests/band_round_turn.rs`, whose corners turn 60° and more,
build at 1e-6.

**A size just under the largest.** The size where the bands come apart is
known in closed form (½ on the half disc of radius 1). Whole top rim:

| ε | builds up to | refuses from |
|---|---|---|
| 1e-6 | 0.5 − 3e-4 | 0.5 − 1e-4 |
| 1e-9 | 0.5 − 1e-5 | 0.5 − 3e-6 |
| 2e-12 | 0.5 − 2e-4 | 0.5 − 1e-4 |

**Where it stops.** The seam's fit is not what refuses: its points are
spaced by the branch point of the rims' crossing (`Seam::crowd`), and it
is within its bound. Limb 3 of the certificate refuses, its transversality
straddling zero in a box beside the node
(`crates/geom-brep/src/ssi/certify.rs`), or, at the coarse ε, its margin
landing in the band ((1e-6, 1e-5), read as 1.3e-6 to 5.7e-6). Where the trims cross at a sine
`s`, the bands' angle at a distance `d` from the node is about `s·d` over
the ball's radius, while a box's own spread is about its width. A box's pad
is a fixed share of `d` (`NODE_PAD_SHARE`, `NODE_PAD_SHARE_R3`), so for a
small enough `s` the spread wins at every scale. Finer knots toward the
node change nothing (tried, down to a share of 0.03 a knot): the pad is not
the link's width.

**What would cure it**: a pad whose share follows the angle that the node's
own reading finds between its two arcs, or a one-point reading of the two
gradients for a torus, which drops the spread's first order.
