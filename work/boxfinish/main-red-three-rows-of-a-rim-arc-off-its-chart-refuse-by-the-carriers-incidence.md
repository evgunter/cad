---
id: main-red-three-rows-of-a-rim-arc-off-its-chart-refuse-by-the-carriers-incidence
kind: issue
title: Main red: three slow rows of a rim arc stood off its chart refuse by another decision than they name
status: open
opened: 2026-12-26
priority: P1
cost: M
---

**Measured 2026-12-26** on main at 4636965840 (with the one line of PR 11691, which
lets geom-brep's tests compile), ε 1e-9, `f64`. All three are in the slow set, so
no PR's gate runs them unless its diff names them. The same three were red at
e3c2872b30.

| row (`pair_section::spline_implicit::`) | what it reads |
|---|---|
| `rest_rows::a_carried_rim_arc_certifies_at_rest_and_refuses_once_a_surface_stands_off_it` | `s = 0.01`, the sphere, the wall a thousand ε off: `Incidence`, decided past the band ("the carrier's points are not on the spline chart"), where the row wants the refusal of an arc off its locus |
| `rest_rows::the_stand_off_is_decided_on_the_runs_band` | the cylinder, the partner 1.25 ε off: `Incidence`, undecided at sample 0 on `ChartIncidence::Spline`, margin 1.25e-9, where the row expects `Escalates` |
| `rim_rows::a_rim_within_eps_of_its_partner_certifies_on_either_side` | lean 0.06, 1.5 ε off: `Incidence`, undecided at sample 0 on `SplineChartRead::Foot`, margin 1.5e-9 |

In all three the carrier's incidence on its chart answers ahead of the reading that
the row is about. Not bisected, and not known whether the rows or the order of the
checks is what moved.

**Done when** the three are green, and the merge that turned them is named here.
