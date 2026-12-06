---
id: a-mirrored-revolved-notch-spends-the-pair-budget-between-its-plate-and-its-flat-cone
kind: issue
title: The revolved notch mirrored across a generic plane is refused on the pair budget between its plate P and its flat cone S, which share an arc and leave it at a sine of 5e-5
status: open
opened: 2026-12-06
priority: P1
---


## Finding

Measured 2026-12-06 by EMBEDCHART's `embedchart/corner-cut-far-vertex`
(dev profile, opt-level 1), on its row
`revolved_notch_bodies::rows::the_revolved_notch_is_embedded_across_its_convex_corners_arc_in_every_pose`
(`crates/topo/src/revolved_notch_bodies/rows.rs`), which pins it.

The revolved notch (`the_revolved_notch(clear(), pose)`, the control
whose narrow arm's end stands five bands over `P`), finished as built
and mirrored across the plane through `(0.1, −0.2, 0.3)` with normal
`(1, 2, 3)` (`FinishedBody::mirrored`), each pair read alone through the door:

| ε | scalar | `S`, `P` | `P`, `T` | every pair |
|---|---|---|---|---|
| 1e-9, 1e-12 | f64, Interval | `Refused(Budget { Pairs { 65536 } })` | `Refused(Budget { Depth { 40 } })` | refused on one of those two |
| 1e-6 | f64, Interval | `Embedded` | `Embedded` | `Embedded` |

The pair `back`, `S` is `Embedded` in the mirror. The other poses (as
built, a hundred units out, non-dyadic) are `Embedded` over every pair,
except the turned one, whose `P` against `T` runs to the depth floor
the same way
(`a-clear-plane-tongue-whose-faces-leave-a-shared-edge-at-a-sine-of-5e-5-is-refused-at-depth.md`).
So in the mirror the `P`, `T` refusal is that row's, and `S`, `P` is
this row's alone.

`S` and `P` share the inner arc `P0–P1` (`r = 1`, `z = 0`) and leave it
at a sine of `5e-5`. **Not** the corner cut's
(`work/embedchart/a-corner-cut-along-an-edge-to-a-convex-corner-leaves-a-half-no-depth-presents.md`):
with `clearance::cut_at` forced to the midpoint each pair reads the
same. The whole body does not: at 1e-12 it is then
`Uncertified { S, stepR, Edge 4v1 }`, a pair the cut's gain certifies. Not traced: the cell chain that spends the budget is not
recorded, nor whether the mirror's rows (re-derived by the finish)
differ from the as-built body's.

## 2026-12-06: the pair reads `Embedded` with the support in the carrier's frame (`embed/framed-support`)

Cause: the distance arm's support read each partial of `S`'s cone chart
enclosed over the cell in world coordinates before the dot with the
direction, so the bound was loose by about `r·Δu²` once mirrored
(`a-curved-cells-support-along-a-direction-loses-its-cancellation-off-the-axes`).
With `geom::Surface::support_along` (each frame leg dotted with the
direction first, the scalar's range enclosed directly), measured at
`332c835a9d`, gate profile, one thread, the pair alone:

| pose | ε | scalar | main `917cf7232` | branch |
|---|---|---|---|---|
| mirrored | 1e-9 | f64 | `Pairs{65536}`, 65 533 splits, 12.1 s | `Embedded`, 50 splits, 0.11 s |
| mirrored | 1e-9 | Interval | `Pairs{65536}`, 65 533, 19.9 s | `Embedded`, 66, 0.13 s |
| mirrored | 1e-12 | f64 | `Pairs{65536}`, 65 533, 14.0 s | `Embedded`, 50, 0.17 s |
| mirrored | 1e-12 | Interval | `Pairs{65536}`, 65 533, 26.8 s | `Embedded`, 66, 0.16 s |
| turned | 1e-9 | f64 | `Embedded`, 32 348, 6.6 s | `Embedded`, 41, 0.15 s |
| as built | 1e-9 | f64 | `Embedded`, 16 | `Embedded`, 13 |

Nothing of this row remains on the branch. The whole body mirrored
reads `Embedded` except at `Interval` and 1e-12, where the walk now
reaches a departure between `S` and `stepR` that main's pair budget
stopped short of:
`the-mirrored-revolved-notch-at-interval-and-1e-12-is-refused-at-a-departure-between-its-flat-cone-and-a-step-wall`.
