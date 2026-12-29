---
id: a-brick-near-the-band-off-a-cut-loft-has-an-edge-not-shown-to-be-one-arc
kind: issue
title: A brick 0.97 zeros off a cut round loft's face has an edge that is not shown to be one arc
status: open
opened: 2026-12-26
priority: P2
cost: M
---

## What

The round loft of `crates/sweep/tests/a_brick_through_what_a_cut_took_from_a_loft.rs`,
kept at `x ≤ 0.3`, united with the brick `[(0.3 + d, 1.3), (0.5, 2), (0.5, 1.5)]`.
At ε 1e-9 and `d` 0.97 zeros either way, the edge where the brick's side meets
the wall refuses its certificate at rest:

`PlaneNurbs(TubeNotOneArc { rungs: 1, cause: Short })`: the pieces of the tube
"stop short of an end of the carrier: no solution lies on the slice through
that end or within the tolerance of it".

| `d` | the loft first | the brick first |
|---|---|---|
| 0.97 | `EdgeUndescribed`, edge `7v11` | builds |
| -0.97 | builds | `OneRecordUncertified`, edge `13v3` |

It builds from 0.85 to 0.95. At -0.99 the brick first refuses by this edge too, and
the other 0.99 poses by the rim's vertex or the result's checks
(`a-brick-just-inside-the-band-off-a-cut-loft-is-refused-by-its-results-checks-in-one-order`).
Both refusals are typed limits, and no body is wrong.
`a_brick_moved_onto_a_cut_whose_edge_is_not_shown_one_arc_is_a_limit` holds
the second.

## Not traced

Why the proof stops short. A guess, not measured: the edge ends at the rim's
vertex, which stands `d` off the brick's plane, and the wall is not square to
that plane, so the curve they meet in passes 1.024 times as far from it. That
is 0.993 zeros here and 0.973 at 0.95, which builds, so what is left under the
zero would have to hold the carrier's own miss as well.
