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

So the two faces cross along the edge and are tangent at its one end,
growing at first order from it. All four quarters of the rim have such
an end. Limb 3's tube encloses that end, so it holds zero at every
rung.

## What the design says

`crates/geom-brep/README.md`, on an edge's contact class: "Where the sine
reaches the band at an end of the edge, that end is read one order
down", and that reading is named for the first-order readings of the
`Intersection` certificate. Limb 3 of a spline × implicit pair has no
such reading at an end that is not a node of the section.

## What would close it

Limb 3 reads an end whose sine vanishes there at first order as the
README says, on the wall's chart, and wall 3 is re-measured. Whether the
union then builds is not known.
