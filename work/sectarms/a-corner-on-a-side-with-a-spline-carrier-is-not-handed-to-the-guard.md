---
id: a-corner-on-a-side-with-a-spline-carrier-is-not-handed-to-the-guard
kind: issue
title: A loft whose corner stands inside a spline edge of another does not unite with it
status: open
opened: 2026-12-26
priority: P1
---


A loft that stands on a loft that was cut before, on part of the cut's rim,
refuses typed in both orders. So does one beside a loft's seam with a corner
inside the seam. No pose gave a wrong body.

## Seen

The same at ε 1e-9, 1e-6 and 1.37e-12. The barrel is the square loft of
half-widths 1, 1.3, 1 at `z` 0, 0.5, 1 (`crates/sweep/tests/walls_that_share_a_side.rs`,
`plinth`), and `w(z)` its half-width.

| pose | barrel first | barrel second |
|---|---|---|
| the barrel cut at `z = 0.6`, and a boss on `[0, w] × [-0.5, 0.5]` there | `CurvedPierceEscalated`, `BoundaryMeeting` | `PointSplitCarrierUnsupported` |
| the barrel's half below `x = y`, and its other half over all of `z` | unites | unites |
| the same, the other half over `z` 0.6 to 1, or 0.5 to 1 | `SplineCrossingUnsettled`, `Floor` | `PointSplitCarrierUnsupported` |
| the same, the other half over `z` 0.25 to 0.75 | `CurvedBooleanUnsupported` | `PointSplitCarrierUnsupported` |

The halves are lofted, not cut, so each has the seam `x = y` as the side of a
wall's rectangle.

## Where it stops

First in the operation, before the interior-loop guard: a point placed on a
spline boundary edge has no parameter there to split at
(`work/splice/a-point-the-pre-pass-places-on-a-spline-boundary-edge-has-no-split-parameter.md`,
whose witness this is). The other order's refusals were not traced.

Then in the guard, once that is mended. A corner that stands on a side is
handed in at the parameter `Curve3::param_near` gives on the edge's carrier
(`crates/topo/src/boolean/spline_known.rs`, `shared`), which answers nothing on
a spline, so the corner is left to the walk. The split's own parameter would
serve.

## Done when

The poses above unite, each with the two volumes' sum.
