---
id: a-marched-arc-ending-on-a-balls-pole-has-no-image-on-the-sphere-chart
kind: issue
title: A marched section arc that ends on a ball's pole has no image on the sphere's chart, so a ball with its pole on a cylinder's or a lofted wall refuses every op
status: open
opened: 2026-12-24
priority: P0
cost: M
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
