---
id: the-mirrored-revolved-notch-at-interval-and-1e-12-is-refused-at-a-departure-between-its-flat-cone-and-a-step-wall
kind: issue
title: The revolved notch mirrored across a generic plane, at Interval and eps 1e-12, is refused at a departure between its flat cone S and the step wall stepR across their shared ruling
status: closed
opened: 2026-12-06
priority: P2
closed: 2026-12-20
---

## Finding

Measured 2026-12-06 on `embed/framed-support` at `332c835a9d` (gate
profile: opt-level 1, LTO off; one test thread, alone).

The revolved notch (`crates/topo/src/revolved_notch_bodies/rows.rs`,
`the_revolved_notch(clear(), pose)`) finished as built and mirrored
across the plane through `(0.1, −0.2, 0.3)` with normal `(1, 2, 3)`,
every face asked at once through `clearance::embedded`, budgets depth
40 and 65 536 pairs:

| ε | scalar | main `917cf7232` | `embed/framed-support` |
|---|---|---|---|
| 1e-9 | f64, Interval | `Refused(Budget{Pairs{65536}}, S, P)`, 65 504 splits | `Embedded`, 190 / 398 splits |
| 1e-12 | f64 | `Refused(Budget{Pairs{65536}}, S, P)`, 65 504 | `Embedded`, 195 |
| 1e-12 | Interval | `Refused(Budget{Pairs{65536}}, S, P)`, 65 504, 21.2 s | `Refused(Uncertified{a: S, b: stepR, shared: Edge 4v1, arm: Departure})`, 449 splits, 0.47 s |

Each pair read alone (`back`,`S`; `P`,`T`; `S`,`P`) is `Embedded` on
the branch in every pose at both scalars and both ε. Edge `4v1` is the
ruling `S` and `stepR` share (`B1–N1`). On main the walk spent its
pair budget on `S`,`P` before it reached this pair; with the support
read in the carrier's frame it reaches it, and the departure is
refused. The measurement lane read the same verdict on
`embed/wedge-clears` (`embed/notch-trace-probe`, `cad503b32f`, its
table on the `S`,`P` row), and EMBEDCHART's midpoint-cut variant read
`Uncertified{S, stepR, Edge 4v1}` on main.

Pinned by
`revolved_notch_bodies::rows::the_revolved_notch_is_embedded_across_its_convex_corners_arc_in_every_pose`
(whole body, mirrored, at `Interval` and ε under `1e-10`).

Not traced: the cell chain at the departure is not recorded. A
departure's rate over a cell reads the chart's partials in world
coordinates
(`a-presentations-rate-along-a-cell-reads-the-charts-partials-in-world-coordinates-before-the-separators-gradient`),
which a mirror makes wider: the first thing to measure.

## 2026-12-07: a second departure behind the first (PR 8643's review)

With `P` out of scope (every face but `P`, mirrored, `Interval`, 1e-12),
the walk refuses at a second departure:
`Uncertified { a: S, b: stepL, shared: Edge 6v1, arm: Departure }`
(0.30 s alone, gate profile), the ruling `S` shares with the other step
wall. `S` against `stepR` alone reads the first (0.07 s). Main and the
branch read both alike. The notch whose rim stands 0.03, 0.3 or five
bands over `P` reads the first as its whole body's verdict, mirrored, at
`Interval` and 1e-12, whatever the gap
(`revolved_notch_bodies::rows::a_notch_whose_rim_stands_inside_the_band_over_its_plate_is_refused_in_every_pose`).

## 2026-12-10 — under the per-cell depth floor (EMBEDCONE, PR 8930)

With the walk's depth floor read per cell (`clearance::below_floor`,
PR 8930), the mirrored notch at `Interval` and ε `1e-12` reads
`Embedded` as a whole body
(`revolved_notch_bodies::at_interval::rows::the_revolved_notch_is_embedded_across_its_convex_corners_arc_in_every_pose`,
hosted probe 48671025399), and the band rows' mirrored control (5
bands) reads `Embedded` too: the departure between `S` and `stepR` is
certified past forty halvings of the pair. PR 8930 drops the row's pins.
Evidence only; the status is EMBED's.

## Closed (2026-12-20, EMBED orchestrator)

The re-measure on main `faae27bf1b` (`a-mirrored-revolved-notch-spends-the-pair-budget-between-its-plate-and-its-flat-cone`, its 2026-12-20 section) reads the whole mirrored body `Embedded` at Interval and ε 1e-12. The pin named above passes there. The departure between `S` and `stepR` does not recur.
