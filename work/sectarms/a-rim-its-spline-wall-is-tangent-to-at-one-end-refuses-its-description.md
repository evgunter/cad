---
id: a-rim-its-spline-wall-is-tangent-to-at-one-end-refuses-its-description
kind: issue
title: A result edge whose spline wall is tangent to the other face at one end alone refuses its at-rest certificate, so klein wall 3 refuses past its join
status: open
opened: 2026-12-22
priority: P0
cost: H
---

Filed by the cone partner (`sectarms/nurbs-cone-arm`, PR 9817), which moved
klein wall 3 onto it. P0 because the curved demo joins wait on it
(`work/splice/curved-demo-joins-build.md`).

## What happens

Klein wall 3 (`demos/tour/src/klein.rs`, `wall3_pinned`): the bulb ∪ the
loop passes the join, then refuses while describing the result's edges:

`EdgeUndescribed { edge: 59v3, failure: Intersection, cause:
DescriptionUncertified { Escalated { check: TransversalityTube,
predicate: "ssi_tube_transversality_straddle" } }, fitted: false }`

The same edge at ε 1e-6, 1e-9 and 1e-12 (measured 2026-12-22 under
`ci-tour`); the margin's enclosure is `[-1.7e-4, 6.3e-15]` at 1e-9.

`EdgeUndescribed` on an unfitted carrier ends as a kernel fault
(`crates/topo/src/boolean/mod.rs`, `refusal`), so a valid pair of parts
is answered as a bug.

## The edge

A quarter of the neck's rim, the circle of radius 0.225 at `z = 3`, from
`(0, 0.225, 3)` to `(-0.225, 0, 3)`, between the neck's cylinder and one
of the loop's spline walls. The slope of the wall's cross derivative out
of the cylinder, measured along that quarter:

| point | slope |
|---|---|
| `(-0.225, 0, 3)` | 2.17e-2 |
| `(-0.159, 0.159, 3)` | 1.53e-2 |
| `(-0.041, 0.221, 3)` | 3.9e-3 |
| `(0, 0.225, 3)` | 2.4e-16 |

So the two faces meet at about 1.2° at one end, and the angle falls to
zero at first order at the other. All four quarters of the rim have such
an end. The straddle is the geometry's, not a wide window's: the sine is
zero at the end itself, so no finer window or higher order of the slope
over one takes zero out of it.

## Why the end is not read as a node

With the rim the wall's side `v = 0`, `φ = f∘S` is zero along it, so
`φ = v·g(u, v)` with `g(u, 0)` the slope above. At the tangent end `g`
is zero and `g_u` is not, so `∇φ = 0` and the Hessian's determinant is
`−g_u²`, negative: the end is a node of the pair, at a corner of the
wall's chart. C2's node end is
`ssi::node::node_box`, and it declines here by two of its tests (read
off the code, not traced on the edge):

- the box about the end must lie strictly inside the wall's knot
  rectangle, and this node is on its corner;
- the end span must reach no farther than the node's settle reach, and
  this edge's carrier is one conic, its image one span or a few.

`a-node-within-a-floor-cell-of-a-side-or-crease-declines` is the sweep's
form of the first.

## What the design says

`crates/geom-brep/README.md`, on an edge's contact class: "Where the sine
reaches the band at an end of the edge, that end is read one order
down", and that reading is named for the first-order readings of the
`Intersection` certificate. Limb 3's node end is the only such reading a
spline × implicit pair has.

## What would close it

Limb 3 reads a node end on a chart's side or corner, for an edge that is
the wall's own row there, and wall 3 is re-measured. Whether the union
then builds is not known.

**2026-12-23, the witness is a test fixture (PR 10224).** The Klein scene's
loop is swept exactly now, and its wall 3 no longer stops here. The fitted
loop this row traces is `demos/tour/tests/common/rim_tangent_loft.rs`, and
`demos/tour/tests/rim_tangent_loft.rs` pins its union with the bulb at the
same edge and the same refusal (`union_stop`, which was `wall3_pinned`).
