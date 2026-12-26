---
id: a-rational-wall-whose-knots-round-a-lap-on-has-no-volume-across-its-seam
kind: issue
title: A face across the seam of a closed wall with unequal weights refuses its volume where the wall's knots do not move a lap exactly
status: open
opened: 2026-12-23
priority: P2
---

## What

The volume lane reads a face past its closed chart's seam on the chart's
net repeated over the laps it touches
(`crates/geom-brep/src/props/quad/cover.rs`, `repeated_u`). A
knot moved a lap on, `k + nP`, rounds unless the domain is kind to it
(`[0, 1]` with dyadic knots is, `[0, 2π]` and a chord-length loft's are
not). Where it rounds, the net is first cut into its Bézier cells, so that
the rounding moves the trim and not the surface. The cut's weights are
enclosures, and `PatchNet` holds its weights in `f64`, so the cut is built
for equal weights only, and a wall with unequal ones refuses
`QuadratureUnsupported`, "a face across the seam of a closed chart with
unequal weights". The same refusal answers a closed wall whose two boundary
rows differ in weight.

No body was found that reaches it: no constructor in the tree makes a face
across a seam, and a lofted circle's knots are dyadic. A boolean that cuts
such a wall across its seam would.

## Fix

Weights held as enclosures through `PatchNet` and the rational lane, or
the cells cut with weights that are exact in `f64`.

## Done when

A rational wall closed over `[0, 2π]`, cut across its seam, has its
closed-form volume.

## A body that reaches it (2026-12-26, SPLINEWALL)

A solid of revolution clear of its axis, its side one closed rational wall in
three equal spans over `[0, 1]`, cut by a plane through its axis: the cut
refuses at rest, since a knot at 1/3 does not move a lap exactly
(`splinewall/ovoid-probe` at `613f38050d`). In four spans it builds. The revolve
will write four, so this needs such a wall from a STEP file.
