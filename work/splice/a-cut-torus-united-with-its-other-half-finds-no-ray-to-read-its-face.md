---
id: a-cut-torus-united-with-its-other-half-finds-no-ray-to-read-its-face
kind: issue
title: "A torus cut by a plane off its axis refuses its two halves' union: the cut edge, left between two faces of the one torus, is not carried as smooth"
status: open
opened: 2026-12-24
priority: P0
cost: M
---

Found by the lane on `a-ball-cut-by-a-rod-combines-with-neither-again`,
2026-12-24.

## What

A torus about `y` (centre circle 2, tube 1) is cut by a brick from
`x = 1.5` to `5`. The half less the brick and the half in common with it
both build. **Their union refuses**, in both orders alike:

| ε | refusal | margin |
|---|---|---|
| 1e-6, 1e-9 | `SeamUnspanned`, on `WedgeChartRead::Span` | invalid |
| 1.37e-12 | `Escalated`, `Coincidence(SectorSide)`, on `EntersRead::Enters` | −2.5e-12, 3.9e-12 |

A cut at `x = 2.3` gives the same. The one at 1.37e-12 comes first, at a
corner, and is `two-copies-of-one-cut-edge-are-measured-as-sector-bounds`.
A cut at `x = 0.5`, through the torus's hole, stops elsewhere at every ε:
near with far at `ConicBendRead::Bend`, far with near at
`CurvedPierceUnsupported`.

It refused earlier before: at `ConicBendRead::Bend`, until a glued face's
corner was read on its partner's plane by the glue's record (PR 10706), and
then at a point that no ray could read in the torus face, until PR 10880.
The id is from that stop.

The less-the-brick operations on the same two halves build
(`a_torus_cut_by_a_plane_answers_the_brick_again`,
`crates/sweep/tests/a_cut_body_answers_its_own_tool_again.rs`).

## Why

Traced at 1e-9, `x = 1.5`. The union glues the cut and takes the two flat
faces out. The cut edge, one fitted spline, is left between two faces of the
torus, both on **one surface** (one `SurfaceKey`). The describing pass
(`boolean::ops::describe_edges`) reads the seam smooth at its witness and
then asks the must-carry rule (`must_carry_reading`) whether the class holds
over the whole edge. It has no bound that carries it along a spline edge of
a torus's chart, and answers `Span` with an invalid margin.

The refusal is honest: nothing is returned, and the seam is smooth. The
question has an answer without that reading. A surface meets itself smoothly
all along any edge in it, and one surface twice never determines the edge's
place, so the rule's answer is that the pair does not carry it, and the edge
rests on its chart image, which it already holds. PR 10966 gives that answer;
the halves are to be read again once it is on main. An analytic edge of the
same union, a circle about the torus's axis, is asked first and passes.

## Done when

The union is the torus, `4π²`, in both orders at 1e-6, 1e-9 and 1e-12.

## Read 2026-12-26 (nothing run)

Does main answer one surface twice yet? By reading this checkout, no. In
`describe_edges` (`crates/topo/src/boolean/ops.rs`) the smooth arm calls
`must_carry_reading` with no question whether the two sides' surface keys
(`s1`, `s2`) are one, and `must_carry_over_edge`
(`crates/geom-brep/src/dihedral.rs`) has no such early answer either. So the
halves' union likely still stops where the row says. The keys are in scope at
that call, before the pair is sorted.
