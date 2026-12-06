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
`(1, 2, 3)` (`FinishedBody::mirrored`), asked over every face pair:

| ε | scalar | verdict |
|---|---|---|
| 1e-9, 1e-12 | f64, Interval | `Refused(Budget { Pairs { 65536 }, a: S 2v1, b: P 4v1 })` |
| 1e-6 | f64, Interval | `Embedded` |

The pair `back`, `S` is `Embedded` in the mirror, and the four other
poses (as built, turned, a hundred units out, non-dyadic) are
`Embedded` over every pair except the turned one, which runs `P`
against `T` to the depth floor
(`a-clear-plane-tongue-whose-faces-leave-a-shared-edge-at-a-sine-of-5e-5-is-refused-at-depth.md`).

`S` and `P` share the inner arc `P0–P1` (`r = 1`, `z = 0`) and leave it
at a sine of `5e-5`. **Not** the corner cut's
(`work/embedchart/a-corner-cut-along-an-edge-to-a-convex-corner-leaves-a-half-no-depth-presents.md`):
with `clearance::cut_at` forced to the midpoint every verdict above is
the same. Not traced: the cell chain that spends the budget is not
recorded, nor whether the mirror's rows (re-derived by the finish)
differ from the as-built body's.
