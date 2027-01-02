---
id: a-path-reading-offers-no-detour-on-a-sphere-a-torus-a-spline-wall-or-to-an-island-chord
kind: issue
title: Ring re-homing by path offers no detour round run vertices on a sphere, a torus or a spline wall
status: open
opened: 2026-11-20
priority: P1
cost: E
refs: [a-union-of-two-axis-placed-revolves-refuses-ring-homing-ambiguous-since-rehome-by-path]
---


Filed by `sect/coaxial-rehome` from its sweep.

## What

A path ([`ring_path::Carrier::paths`]) that runs through a loop vertex
reads in the zero band and says nothing. Ring re-homing on a cylinder
or a cone now asks detours after the plain paths
(`ring_path::Carrier::detours`, `Quadric::turns`). Each detour turns at
the azimuth or the height of a run edge's midpoint, so it goes round
vertices that share the ring vertex's and the outer loop's azimuths and
heights (`chord_join::path_ring_side`). Two readings of the same shape
have no detour:

- **Ring re-homing on a sphere, a torus or a spline wall.**
  `Quadric::turns` returns none there. A sphere offers its one
  great-circle arc, a torus its two meridian/parallel paths, and a
  spline wall its iso paths. A ring vertex whose every path to every
  outer-loop point passes a run vertex reads `Undecided` and refuses
  `RingHomingAmbiguous`. A sphere revolved about the axis that its
  neighbours share puts its seam and section vertices on common
  meridians and parallels, as the coaxial cylinders did.
- **An island's winding** (`chord_join::IslandReading::read_paths`).
  It asks each outer-loop point's plain paths to the closing chord's
  midpoint `q` and no detour. An outer-loop point whose every path to
  `q` passes a run vertex says nothing. A face whose every point says
  nothing refuses `SectionInvariant` ("no outer-loop point ... reads
  which side of a ring-lane island it is on").

No body had been seen to reach either case until 2026-12-27 (below).

## Candidate

On a sphere, a turn is a point of the great circle through the guide
and `to`. On a torus, a turn is `to`'s meridian at the guide's
azimuth, or `to`'s parallel at the guide's minor angle. For the island
winding, chain `Carrier::detours` after each reference's plain paths in
`read_paths`, steered by the run edges' midpoints. The arrival is the
onward path's, so the lean reading is unchanged. A test needs an island
whose every outer-loop point is aligned with a run vertex on the way to
`q`.

## Re-banded P2 (PR 7181's review, 2026-11-20)

`sect/rimside-retires` puts every one-site loop that is not on a plane
onto the island reader's paths. Those paths have no detour, and on a
sphere there is one great-circle path per reference. On a coaxial
sphere, a closed loop can have every reference aligned through the
site vertex. That is the same shape as the P0 this row was filed
from. The review judged it likely reachable, but no body has been
seen to hit it.

## Now reached by a body (2026-12-15, LATHE)

The tour's die with a pip moved to 0.58 reaches the sphere case: every
reference of a re-homing on a pip ball lies on one great circle, and
the reading is `Undecided`. Its cause is upstream (ORBIT's
`a-sphere-cut-ins-meridian-mef-leaves-the-faces-rings-in-the-old-lune`);
a sphere detour alone moves that row on to `SectionLoopMixed`.

## The island's winding is reached too, on a cone and a rod (2026-12-23, SECTARMS)

The rod and cone of `sectarms/a-boolean-of-a-thin-rod-30-eps-off-a-cone-panics-in-a-debug-build`
(θ 0.6, r 0.05, 30 ε inside the cone's side) at ε **1e-6**: union,
intersection and difference all refuse `Join(BooleanJoin(SectionInvariant
{ what: "no outer-loop point ... reads which side of a ring-lane island it
is on (every path to the closing chord meets the island's boundary in the
zero band)" }))`. Typed, no body. Run by 10120's reviewer with geom-brep's
debug assertions off. That the missing detour is the cause is read off
the message, not traced: two arcs stand within a few ε of each other
there, so a detour may meet the band as well.

## A body that reaches the island's winding (2026-12-26)

Found by `importgate/marched-results`, on main at `2fbbdaef7aa`. The unit ball
poled along z (`sweep::test_support::ball_poled_z`) and a rod of radius 0.3 and
half length 1.5 along y through its centre: union, subtraction and intersection
all refuse `SectionInvariant` ("no outer-loop point of a cylinder, sphere, cone,
torus or spline face reads which side of a ring-lane island it is on"), at 1e-9
and at 1e-6. With the rod along the poles it builds. This ball
and a cone of 0.5 to 0.2 about y through its centre refuse alike.

## The island's winding is reached by plain bodies (2026-12-26, SECTARMS)

Raised to P0, since these are plain bodies. On main at 0eb957ea38, with the ball poled on `z` and the
other body turned about `y`, these refuse the same `SectionInvariant` at
ε 1e-9:

- the unit ball about the origin and the cone of base radius `√0.91` at
  `y` = 0.3 with its apex at 1.1: union, difference and meet;
- the drum of radius 0.8 from 0.2 to 0.7 and the ball of radius
  0.806225774829855 about `(0, 0.1, 0)`: difference and meet;
- the same drum bored along its axis (radius 0.3) and the ball of that
  radius about `y` = 0.6 or 0.8: all three.

Poled on `x`, on `y` or aslant, the ball and the cone unite and meet. That
the missing detour is the cause is read off the message, not traced.

A ball cut in three re-homes a ring on the sphere past a chord, and builds
at every pole (`crates/sweep/tests/a_body_cut_in_two_unites_again.rs`).

## 2026-12-27: a body reaches it (from BOXFINISH, PR 11920)

A ball bored at right angles to its poles. `f64`, default ε, on main at 3b289eb4f8c: the ball of
radius `√2` poled along z (`sweep::test_support::ball_poled_z`), less a round bar of radius 0.1 along
y through its centre, the bar a full revolve about its own axis. It refuses

`Join(BooleanJoin(SectionInvariant { what: "no outer-loop point of a cylinder, sphere, cone, torus or
spline face reads which side of a ring-lane island it is on (every path to the closing chord meets the
island's boundary in the zero band)" }))`

| the bar | answer |
|---|---|
| along y, or turned 0.05 or 0.3 about z, so still square to the poles | refuses |
| along y turned 0.05, 0.3 or 1.1 about x, or 0.3 about y | builds |
| along z, through the poles | builds |
| the same bar extruded from a circle of two arcs, in each of these poses | builds |

A ball revolved about y refuses the same with the bar along z, square to its own poles, and
builds in the other seven poses. Every body that builds has the volume of the ball less the bore. So one lone
revolve's seam decides, and the size of the turn that cures it was read at 0.05 alone. Not traced.

## A blind hole square to the poles (SECTARMS, 2026-12-29)

The unit ball about the origin, less a peg along `x` from 0.5 to 1.5 at `y` = 0.2, with the ball poled on `z` and
its seam at `x > 0`. On main at 0a429e6f53a, and at 5873a9d0559 with PR 11525 merged, alike:

| peg radius | ε 1e-6 | ε 1e-9 | ε 1.37e-12 |
|---|---|---|---|
| 0.05 or 0.19 | `SectionInvariant` | `SectionInvariant` | `RingWinding`, in band |

With the peg turned 5 degrees about `y` it builds at all three (read at radius 0.19). So the two refusals are one
shape, and which of them comes turns on ε.

The same two come from a flat 0.95 from the middle on a ball poled on `x` with a hole of radius 0.05 through its
centre line, at 1e-6 alone: `SectionInvariant` with the flat at 0, 5, 15 or 180 degrees from the pole and the hole
100 degrees further, `RingWinding` at 40 and 300 (read with PR 11525 merged). That the missing detour is the cause is read off the
message, not traced.

## The island's winding is cured (SECTARMS, 2026-12-30)

Not by a detour. Where neither the closing chord's middle nor any edge of the run tells, the chord is aimed at off
its middle, at 0.30 and 0.63 of it (`IslandReading::beside_the_middle`). Where both tell they must agree, since
nothing shows that the chord crosses its run nowhere between its ends.

**Why the middle was silent**, read off the paths of the blind hole above: the poles' meridians run along the rim at the
middle of its chord, so they arrive across nothing, and the ball's seam sees that point only through the rim's one
vertex. The hole and the seam stand on the ball's equator together.

Every pose above was run again at ε 1e-6, 1e-9 and 1.37e-12:

| pose | now |
|---|---|
| the ball of radius √2 bored square to its poles, at three turns | builds, at the closed form |
| the unit ball less a peg along `x`, radius 0.05 and 0.19 | builds, at the volumes of the peg turned 5 degrees and of the ball with its seam turned |
| the flat at 0, 5, 15, 40, 180 and 300 degrees, with the hole | builds, at the closed form |
| the unit ball and the cone | union, meet and cone less ball build at the closed form; ball less cone refuses `EdgeInFace`, `PartsTouch`: it touches itself along the cone's rim |
| the thin rod inside the cone's side | builds at 1e-6 and 1e-9, the four volumes adding up; at 1.37e-12 its section runs out of ruling cells |
| the drum of radius 0.8 and the ball about `y` = 0.1 | refuses as with the pole on `x`: `CurvedPairUnsupported`, and `NegativeVolume` for the drum less the ball (`germ/a-post-less-a-ball-poled-off-its-axis-finishes-with-a-negative-volume`) |
| the drum bored, and the ball about `y` = 0.6 or 0.8 | refuses `TornComponent`, that row's too |

No pose that was run finishes with a wrong volume.

**What is left here** is ring re-homing. P1 and no longer P0: the one body seen to reach it, LATHE's die, comes there by
another row's cause.
