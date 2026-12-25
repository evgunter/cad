---
id: a-marched-arc-ending-on-a-balls-pole-has-no-image-on-the-sphere-chart
kind: issue
title: A marched section arc that ends on a ball's pole has no image on the sphere's chart, so a ball with its pole on a cylinder's or a lofted wall refuses every op
status: closed
opened: 2026-12-24
priority: P0
cost: M
closed: 2026-12-24
---

Found by `sectarms/a-loop-on-a-spline-chart` (PR 10281) and measured on
main `3e5f297869`, at ε 1e-9 unless said.

## What

A ball centred on a wall and poled along the wall's ruling has both poles
on the wall, so the section loop runs through them and the join gives it a
vertex at each. Every op refuses, on the arc's half-edge on the ball:

```
ResultInvalid { NotFinished [Pcurve { Certify { NoGeneralLane { chart: Sphere,
  carrier: Nurbs, gap: Pose { piece: 0, channel: Azimuth } } } }] }
```

It is not the lofted wall's: a round post refuses the same way.

| host | ball, poled along `y` | ∪ ∩ ∖ |
|---|---|---|
| a post, axis `y`, radius 1, `y ∈ [−1, 1]` | `(1, 0, 0)`, r 0.2; `(1, 0.03, 0)`, r 0.2 | the refusal above |
| the post | `(1, 0, 0)`, r 0.3 | the same, but ∖ reads the sector in band: `Escalated { check: GeneralLane }`, `ProjectedRead::Sector`, margin `−1.70e-9` |
| a loft of squares of half-widths 1, 1.25, 1 at `z = 0, ½, 1`, degree 2 | `(1.25, 0, 0.5)`, r 0.2 and 0.25; `(1.25, 0.03, 0.5)`, r 0.2 | the refusal above |
| `sweep::test_support::loft_prism`, a flat wall at `y = 1` stored as a spline | `(0, 1, 1)`, r 0.25, poled along `x` | the refusal above |
| the loft | `(1.25, 0, 0.5)` and `(1.25, 0.03, 0.5)`, r 0.3 | stops earlier, at a sector side ([[a-ball-tangent-edge-at-a-lofted-wall-reads-its-side-off-a-chart-point-good-to-eps]]); at ε 5e-10 the first of them passes that and refuses as above |

Controls: the same balls poled along `x` build at the right volume on both
hosts, and so does a ball at `(0.95, 0.03, 0)`, r 0.2, on the post, whose
poles are off the wall, at every pole direction. Poled along `z` the balls
on the wall refuse for GERM's `interior-loop-cut-in`.

## Cause

Read from the code. An arc's first or last piece that ends on a chart's
singular point has its radial hull on the axis, so no azimuth sector holds
it. The projected image reads such an end off a reduced radial instead,
for two pairs only (`geom_brep::reads_singular_ends`,
`crates/geom-brep/src/pcurve_cache/projected.rs`): a conic on a sphere
(`PoleEnd`, PR 7180) and a spline on a cone (`ApexEnds`, PR 9745). A
spline on a sphere is not one of them, so `topo::pcurves::singular_ends`
states no end and the piece refuses. Both arcs here are the march's fitted
splines.

## The likely shape

`ApexEnds`' reduction (the end span's radial numerator with the end
control's term dropped, divided by `s`) asks nothing of the cone: it needs
a net whose end control is on the axis. What is the cone's own is check
4's reading of the end (`apex_reading`: the part ending there bounded
whole by `|v_P| + |ξ̂|`, the other parts through the cone's Lipschitz
bound) and the stored row's coordinates. The sphere needs that reading in
its own terms.

A stated end is read only where it is the net's own domain end
([[an-apex-end-inside-a-nets-domain-takes-no-reduced-radial]]). A loop's
arc is read on its clamped view of its span, whose end is the pole's
parameter, so it should pass; not measured.

## Done when

The table's poses build on both hosts at their volumes, at ε 1e-6, 1e-9
and 1e-12, or stop past the pcurve at a refusal of another name; and the
bodies mesh, or what stops the mesh is named (the cone's apex images do
not: `sectcone/an-apex-images-rate-and-speed-bounds-refuse-through-the-singular-set`).

## What closed it

`geom_brep::pcurve_cache::projected` ("An end on the pole") reads a net's
azimuth at a pole off its end span's reduced radial `G`, as the cone's does
at an apex. Check 4 keeps the sphere's own incidence and Lipschitz bound,
which divide by no distance from the axis, and adds `2·L·|q|` for the term
the reduction drops. Three readers then needed the same azimuth:

- **the volume** (`props::quad::rotational`): the rate reads `G` on an end
  span, and an edge by the axis is cut into spans short against their
  distance from it (`RationalEdgeQ::graded_off_the_axis`). Without the
  cuts, a ball whose pole is `2·10⁻⁴` off the arc read its area too wide to
  take a side from;
- **the mesh's speed bound** (`pcurve_cache::speed`): the turning speed of
  `G`, which a cone's apex end reads too;
- **point in face**, which reads the image and needed nothing.

## Measured

Each body against its volume from slices, 343 points about the ball and a
checked mesh, in all three operations and both orders, on the two hosts and
the flat wall (`sweep` `a_rod_through_a_lofted_wall`,
`a_ball_with_its_poles_*`):

| pose | outcome |
|---|---|
| the post, r 0.2 and 0.3; the loft, r 0.2, `y` 0 and 0.03; the prism | builds |
| the post, pole tilted off the wall by 0.5 and 1 ε, and by 1e-3 | builds |
| tilted by 2 to 4.9 ε | `ResultInvalid`, `Certify`, `Escalated`: the arc ends on the ball's vertex, up to ε from the pole, and its image there is in the band's gap |
| tilted by 5 to 50 ε | `Escalated` over `VertexOnCurvedFace`: the ball's vertex at the pole is between ε and 10 ε off the wall |
| the loft, r 0.3 | stops at the sector side at `y = 0` at every ε, and at `y = 0.03` at 1e-9; builds there at 1e-6 and 1e-12 ([[a-ball-tangent-edge-at-a-lofted-wall-reads-its-side-off-a-chart-point-good-to-eps]]) |

Every operation and order answers alike there, and each ε
([[a-ball-whose-pole-is-2-to-50-eps-off-a-wall-is-undecided]]). Past 50 ε the
vertex is off the wall and the arc runs by the pole, and what answers is by
ε. At 1e-6 tilts of 51 to 1000 ε build and mesh, and 1e4 ε (a tilt of 1e-2)
stops at `SectorPairRead::FaceDeparture`
([[a-ball-tilted-by-1e-2-on-a-wall-refuses-its-departure-at-1e-6]]). At 1e-9, 51 to 130 ε stop at the
azimuth's period gate
([[an-arc-running-close-by-a-balls-pole-refuses-its-azimuth-period]])
with the post first, and from 55 ε build with the ball first, some of them
with no mesh
(`work/tesslane/a-sliver-between-an-arc-and-a-balls-pole-does-not-mesh.md`);
from 160 ε all build and mesh. At 1.37e-12 every tilt measured from 51 to
1e4 ε (1.4e-8) stops at the period gate, and 1e-3 builds. There
`point_in_solid` leaves some points round the ball unplaced, as it does
round the ball turned right away
(`work/sectcone/the-moved-rods-meets-answer-no-point-within-them-at-the-least-eps.md`).

The prism's ball poled along `z` stops in the sweep, before any image:
[[a-balls-seam-lying-in-a-flat-spline-wall-refuses-the-sweep]].
