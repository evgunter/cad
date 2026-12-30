---
id: a-cut-torus-united-with-its-other-half-finds-no-ray-to-read-its-face
kind: issue
title: A torus cut by a plane through its hole refuses its two halves' union at a curved pierce
status: closed
opened: 2026-12-24
closed: 2026-12-29
priority: P0
cost: M
branch: splice/torus-halves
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

The union of the halves cut at `x = 0.5` is the torus, `4π²`, in both orders at
1e-6, 1e-9 and 1.37e-12, with a row. The other cuts are done or held elsewhere:
the last section says which.

## Read 2026-12-26 (nothing run)

Does main answer one surface twice yet? By reading this checkout, no. In
`describe_edges` (`crates/topo/src/boolean/ops.rs`) the smooth arm calls
`must_carry_reading` with no question whether the two sides' surface keys
(`s1`, `s2`) are one, and `must_carry_over_edge`
(`crates/geom-brep/src/dihedral.rs`) has no such early answer either. So the
halves' union likely still stops where the row says. The keys are in scope at
that call, before the pair is sorted.

## The halves unite at 1e-6 and 1e-9, and the volume is right (2026-12-27, CIW)

On main `837651b23bd` the cut at `x = 1.5` builds in both orders, each body with
6 vertices, 12 edges and 6 faces. The volume against `4π²` (runs 52069133430 and
52069119993):

| ε | order | volume − 4π² | pad |
|---|---|---|---|
| 1e-6 | near ∪ far | −4.9e-9 | 1.5e-5 |
| 1e-6 | far ∪ near | −1.4e-14 | 1.5e-5 |
| 1e-9 | near ∪ far | −6.3e-13 | 1.9e-8 |
| 1e-9 | far ∪ near | −2.1e-14 | 1.9e-8 |

So the refusal that `a_torus_cut_by_a_plane_answers_the_brick_again` expects of
the union is out of date at those two ε, and the test is red there: in the
nightly of 2026-12-27 (52062352842), and before it at `cf29078e6ca` at 1e-9 (run
52034651374). At 1.37e-12 it passes, so the union still refuses there, at the
corner that the table above gives.

**Not read:** the merge that changed it, and the cuts at `x = 2.3` and `0.5`.
PR 10966, which gives the answer named above, is still open, so it is not what
changed it.

**Left:** the test's expected refusal becomes the whole torus at 1e-6 and 1e-9,
and the union at 1.37e-12.

## Read again 2026-12-29: the cut through the hole is what is left

Run at `0d822e6b72e`, which has PR 10966, in both orders at 1e-6, 1e-9 and
1.37e-12.

| cut | answer |
|---|---|
| 1.2, 1.5, 1.7, 2, 2.6 | the torus at every ε, held by `a_torus_cut_in_two_unites_again` |
| 2.3 | the torus at 1e-6 and 1e-9; at 1.37e-12 `SectorSide`, which is `two-copies-of-one-cut-edge-are-measured-as-sector-bounds` |
| 0.5 | `CurvedPierceUnsupported` at every ε, in both orders |

At `x = 0.5` the plane passes through the torus's hole, and both parts build
(4 vertices, 6 edges, 4 faces each, tier 3 clean). The union's refusal names an
edge of the first operand against a face of the first operand. The stop at
`ConicBendRead::Bend` that near with far had is gone. Which reading refuses is
not traced.

## Closed 2026-12-29 (`splice/torus-halves`)

**Two readings refused the cut at `x = 0.5`, one behind the other.** Through the
hole the section is two exact ovals (`Spiric`), and the two halves state each in
opposite frames.

1. `reduce::interior` asks where a half's oval meets the other half's wall's
   boundary, which holds the copy. `curve_pair::meet` read one curve on two
   splines and on two conics and not on two spirics, so the walk ran out of
   pieces, and that is `CurvedPierceUnsupported`.
2. `describe_edges` then asked how the walls meet along the oval, and
   `contact_held` had no answer along a spiric (`SeamUnspanned`).

Two spirics whose stored values bound them within the zero all round are now one
curve (`curve_pair::one_spiric`), and one smooth sheet on both sides of a spiric
or a periodic edge touches itself.

The union is the torus at 0.2, 0.5, 0.8 and 0.99, and on planes tilted against
the axis that leave open cuts. `a_torus_cut_in_two_unites_again` holds 0.5 and
2.3, and a pipe cut through its bend.

The union at 0.5 builds at `Interval` as well: `contact_held` takes one record on
both sides for one surface, and no longer asks that each of its stored values be
a point, which a turned torus's are not.

**What the closing does not cover.** "At the three ε, in both orders" is met for
the union. The united torus **cut again on the same plane refuses** at `x = 0.5`,
at every ε: an oval that is no edge of the brick's cut meets a plane face
(`PlanarCrossing`), which `spiric-operand-edges-reopen-with-their-first-producer`
(REACHHOLD) holds. At 1.37e-12 the united torus less one of its halves refuses at
the other cuts (`CutOnRay`):
`a-boolean-or-split-corner-turns-on-a-splines-fitted-slope` (SPLITDOOR). And a
plane so steep that it leaves a closed fitted loop refuses the union itself:
`a-closed-spline-edge-of-both-solids-is-copied-by-no-joiner` (SECTARMS),
`coincident-spline-copies-on-two-nets-walk-to-the-piece-budget` (NEARCOPY).
