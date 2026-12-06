---
id: the-shells-cavity-ask-costs-seconds-on-a-few-curved-faces-at-under-two-hundred-cells
kind: issue
title: The verdict door asked of a shell's four- or five-face curved cavity costs 6 to 10 s at opt 0 over under 200 discharged cells; the battery and the windows take under 0.1 s of it
status: open
opened: 2026-12-06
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
