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
| the barrel cut at `z = 0.6`, and a boss on `[0, w] × [-0.5, 0.5]` there | `CurvedBooleanUnsupported` | `PointSplitCarrierUnsupported` |
| the barrel's half below `x = y`, and its other half over all of `z` | unites | unites |
| the same, the other half over `z` 0.6 to 1, or 0.5 to 1 | `SplineCrossingUnsettled`, `Floor` | `PointSplitCarrierUnsupported` |
| the same, the other half over `z` 0.25 to 0.75 | `CurvedBooleanUnsupported` | `PointSplitCarrierUnsupported` |

The halves are lofted, not cut, so each has the seam `x = y` as the side of a
wall's rectangle.

## Where it stops

Traced on main `ae5e92e514` with the split parameter supplied by a local
prototype. Four things stand in the way, in this order:

1. **The split has no parameter.** A point placed on a spline boundary edge has
   none there to split at
   (`work/sectarms/a-point-the-pre-pass-places-on-a-spline-boundary-edge-has-no-split-parameter.md`,
   whose witness this is). `PiecedArc::contact` (`crates/topo/src/pieced_arc.rs`)
   finds one, a piece's middle within the band's zero of the point, and drops
   it. With the nearest parameter supplied, the splits land within 1e-15.
2. **An edge along its copy on another net is not read as one run**
   (`work/sectarms/coincident-spline-copies-on-two-nets-walk-to-the-piece-budget.md`).
   The boss on the cut rim refuses here in both orders, and the half over `z`
   0.25 to 0.75 with the barrel first: `Unsettled::Exhausted`, raised as
   `CurvedBooleanUnsupported`. The edge that is split and the edge on it are one
   curve over one stretch, but on different nets, so this holds after the split too.
3. **An edge that ends on a side of a spline wall, or passes it there, is not
   settled**: `SplineCrossingUnsettled`, `Floor`. The halves over `z` 0.6 to 1 and
   0.5 to 1 refuse here in both orders, and the one over 0.25 to 0.75 with the
   half first. It is the refusal of
   `work/sectarms/a-union-of-two-lofts-refuses-where-their-corners-are-near-and-apart.md`;
   whether it is the same cause was not traced.
4. **The guard is not handed the corner.** It is handed in at the parameter
   `Curve3::param_near` gives on the edge's carrier
   (`crates/topo/src/boolean/spline_known.rs`, `shared`), which answers nothing
   on a spline. The split's own parameter would serve. No pose has reached this
   yet.

## Done when

The poses above unite, each with the two volumes' sum.
