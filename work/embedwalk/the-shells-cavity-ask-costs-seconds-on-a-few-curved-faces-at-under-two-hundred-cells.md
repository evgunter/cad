---
id: the-shells-cavity-ask-costs-seconds-on-a-few-curved-faces-at-under-two-hundred-cells
kind: issue
title: The verdict door asked of a shell's four- or five-face curved cavity costs 6 to 10 s at opt 0 over under 200 discharged cells; the battery and the windows take under 0.1 s of it
status: closed
opened: 2026-12-06
closed: 2026-12-08
priority: P1
---


## Finding

Measured 2026-12-06 for EMBEDGATE (lane f64-cavity, on main
`136648b158`) with the shell's cavity gate asked at f64
(`the-f64-cavity-gate-refuses-thirty-two-valid-shells`, local and
uncommitted; dev profile, topo at opt 0, one test at a time).

Timed inside `topo::shell`'s `cavity_embedded` and `clearance::embedded`:

| cavity | faces | tier 3 battery | windows + reading | `embedded` total | discharged / splits / certified |
|---|---|---|---|---|---|
| `sf2b_r2_probes::r2_a_conical_wedge_hollows_with_hyperbolic_meridian_edges` (1st) | 5 | 21 ms | 47 ms | 8.0 s | 164 / 150 / 48 |
| the same (2nd) | 5 | 22 ms | 47 ms | 9.2 s | 195 / 181 / 45 |
| `shell7_seam_corner::a_partial_two_arc_torus_hollows_to_its_measured_volume` | 4 | 15 ms | 56 ms | 6.1 s | 149 / 140 / 50 |
| `spiric_rim::the_elbow_hollows_to_its_measured_volume` | 4 | 15 ms | | 6.3 s, 9.8 s | 150 / 141, 204 / 195 |
| `shell8_r2_probes::r2_three_solids_on_one_sphere_chart_open_additively` (×10) | 7 | 4 ms | | 1.4 to 1.6 s | 2,709 / 2,687 |

So nearly all of the time is the sweep, at 30 to 60 ms a discharged
cell on these carriers (torus, cone, spiric), against about 0.5 ms on
the sphere chart. Where in the sweep it goes (the certificate, the
station search of the `Crosses` closure, the distance test) is not
traced; `work/certread/a-replay-that-nearly-certifies-costs-fifty-times-one-that-stops-early.md`
is a candidate.

With the switch, 23 tests of the shell's cavity modules cross 1 s
alone (the gate's fast-set bar), from 0.1 to 0.9 s on main: listed in
the f64 cavity row's `## Measured` of 2026-12-06. The switch can move
them to the slow set, but `shell` on these bodies costs seconds for a
user too.

## Traced (2026-12-08)

On hosted probes (topo at opt 1, the shell's gate switched to ask at
f64 on the probe branch only), timed inside `Bound::pair` and then
over every top-level `fn` of `injective.rs`:

- **The certificate is the time.** `certify_pair_in` took 98 to 99% of
  `pair_total` on all three curved cavities, and inside it `present`
  (the departure's presentation of each cell, `first_order`) took
  99%. The region reading, the distance test, the support test, the
  locals, `Near::of` and the `Crosses` closure's station search
  (`offer`, 11 calls in one ask, 6 ms) are each under 1%. The
  certread row is not this: no replay or retry ladder is on the path.
- **Torus and spiric: the copy scans.** `present_line_corner`'s
  `wall_past` (`wall_told`) and `leaves_line`'s `walk_from_vertex`
  (`copy_misses`) re-evaluated a wall's 64 pieces on every whole-turn
  copy `copies` yields, which on a cell of these charts is about a
  hundred: `ChartCurve::at` ran 3.3 to 4.4 million times in one ask.
  `wall_told` returned `true` within 16 halvings on every call; the
  time was the copies, not the budget.
- **Cone: `graph_read`**, 5 ms a call, filed on EMBED's slate
  (`work/embed/the-conical-wedges-certificate-time-is-its-curved-edges-graph-read.md`).
- **Repeated presentations**: 39 to 52% of `present`'s calls repeat a
  (face, cell, shared cell) the ask already presented, filed on EMBED's
  slate (`work/embed/a-cells-presentation-is-read-again-for-every-pair-it-joins.md`).

## Closed (2026-12-08)

The copy scans read a wall's pieces once and shift them per copy
(`wall_told`, `copy_misses` through `piece_images`), the same
arithmetic operand for operand. `embedded` on the hosted runner, one
ask each, before and after, receipts identical:

| cavity | before | after |
|---|---|---|
| `shell7_seam_corner::a_partial_two_arc_torus_hollows_to_its_measured_volume` | 3276 ms | 782 ms |
| `spiric_rim::the_elbow_hollows_to_its_measured_volume` | 3428, 2632 ms | 698, 966 ms |
| `sf2b_r2_probes::r2_a_conical_wedge_hollows_with_hyperbolic_meridian_edges` | 2592, 1669 ms | 2080, 1691 ms |
| `shell8_r2_probes::r2_three_solids_on_one_sphere_chart_open_additively` (×15) | 117 to 129 ms | 74 to 129 ms |

The cone's cost and the repeated presentations are the two EMBED rows
above.
