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
| the barrel cut at `z = 0.6`, and a boss on `[0, w] × [-0.5, 0.5]` there | `EdgeUndescribed`, `Unplaced` | `EdgeUndescribed`, `Intersection` |
| the barrel's half below `x = y`, and its other half over all of `z` | unites | unites |
| the same, the other half over `z` 0.6 to 1, or 0.5 to 1 | `SplineCrossingUnsettled`, `Floor` | `SplineCrossingUnsettled`, `Floor` |
| the same, the other half over `z` 0.25 to 0.75 | `SplineCrossingUnsettled`, `Floor` | `SplineCrossingUnsettled`, `Floor` |

A post with one straight spline wall, whose top rim runs along `y = 0.3` and
comes back over that line, and a block on it whose lower front edge is on the
line (`crates/topo/tests/a_rim_that_comes_back_over_its_run.rs`): the post first
refuses `SplineCrossingUnsettled`, `Tangency`, where the rim lies in the block's
leaning front, and the block first `DescriptionUncertified`, `Unimplemented`,
at the join.

The halves are lofted, not cut, so each has the seam `x = y` as the side of a
wall's rectangle.

## Where it stops

Three things stand in the way. A
point placed on a spline boundary edge had no parameter there to split at,
which was a fourth, ahead of them, and is closed
(`work/sectarms/a-point-the-pre-pass-places-on-a-spline-boundary-edge-has-no-split-parameter.md`).

1. **An edge of the union is not described.** The boss on the cut rim refuses
   here in both orders, for three causes. An edge along its copy on another net
   stood ahead of them, and is closed
   (`work/sectarms/coincident-spline-copies-on-two-nets-walk-to-the-piece-budget.md`).
   - **A row that two walls share is taken only at a wall's side.** The rim at
     the cut is an inner row of the barrel's wall, whose net the cut leaves
     whole, so its proof as an intersection is asked for as a general section's
     and does not show one arc (`TubeNotOneArc`, `AlongSide`). An inner
     row is a shared row where the wall is smooth across it by its knots.
   - **An edge's image is asked for over its whole spline, not its own part.**
     The rim is split at the boss's corners and each piece keeps the whole net.
     Past the piece's end the net leaves the wall it is read on, which reads
     off it, and the edge says only that it has no place
     (`SplineFaceUnread::Unplaced`).
   - **A plane that meets a wall in one row is marched, not read as the row.**
     The section is then a fitted curve beside the row that the wall states,
     and one rim has two carriers.
2. **An edge that ends on a side of a spline wall, or passes it there, is not
   settled**: `SplineCrossingUnsettled`, `Floor`. The halves over `z` 0.6 to 1,
   0.5 to 1 and 0.25 to 0.75 refuse here in both orders. It is the refusal of
   `work/sectarms/a-union-of-two-lofts-refuses-where-their-corners-are-near-and-apart.md`;
   whether it is the same cause was not traced.
3. **The guard is not handed the corner.** It is handed in at the parameter
   `Curve3::param_near` gives on the edge's carrier
   (`crates/topo/src/boolean/spline_known.rs`, `shared`), which answers nothing
   on a spline. The split's own parameter would serve. No pose has reached this
   yet.

## Done when

The poses above unite, each with the two volumes' sum.
