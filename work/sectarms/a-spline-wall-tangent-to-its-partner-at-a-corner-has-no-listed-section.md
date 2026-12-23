---
id: a-spline-wall-tangent-to-its-partner-at-a-corner-has-no-listed-section
kind: issue
title: A spline wall tangent to its partner at a corner of the wall has no listed section, so klein wall 3 stops at the interior-loop guard
status: open
opened: 2026-12-23
priority: P0
cost: H
---

Filed by the tangent-end unit (`sectarms/nurbs-cone-arm-3`), which moved
klein wall 3 onto it. P0 because the curved demo joins wait on it
(`work/splice/curved-demo-joins-build.md`).

## What happens

Klein wall 3 (`demos/tour/src/klein.rs`, `wall3_pinned`), the bulb ∪ the
loop, joins, describes every edge and passes its gates, then stops at the
guard that no section loop went unseen
(`crates/topo/src/boolean/ops.rs`, `guard_refusal`), at ε 1e-6 and 1e-9
(measured 2026-12-23 under `ci-tour`):

`CurvedPairUnsupported { op: Union, site: InteriorLoopGuard, face: 4v1
Cylinder, other_face: 3v3 Nurbs }`

The guard reads the pair's listed section, and has none for this one.

## The pair, small

`crates/geom-brep/src/pair_section/spline_implicit/rim_rows.rs` holds a
wall resting on a quarter of a cylinder's rim of radius 0.225 and tangent
to the cylinder at one end of it: klein's shape. `pair_section` refuses
it at both ε:

`Unaccounted { "the exhaustiveness subdivision exceeded its 200000-cell
budget" }`

The same for a sphere and a cone on the rim, and for a tangency at the
other end or a wall as shallow as klein's. The same walls with no tangency
are listed, in under 0.2 s. That klein's own pair refuses for this cause
is inferred from the fixture, not traced on the bottle.

## Why

The tangent end is a node of the pair on a corner of the wall's chart
(`φ = v·g(u, v)`, `g` zero there). The regularity sweep
(`pair_section/spline_implicit/sweep.rs`) accounts a critical cell only by
a region lying strictly inside its piece, and no such region holds a cell
at a corner. `a-node-within-a-floor-cell-of-a-side-or-crease-declines` is
the same limit for a node near a side.

## What would close it

The sweep accounts the cells about a node on a chart's side or corner, and
the arcs read that node as a vertex. C5 (`crates/geom-brep/README.md`) is
to be settled for it first, as that row says.
`ssi::node::node_end` proves what such a region would need: a critical
point at the end, and no other in the part of a box about it that lies on
the chart. Whether the union then builds is not known.
