---
id: main-red-five-slow-rows-fail-before-the-escalation-pr
kind: issue
title: main red: five slow-set rows of geom-brep and sweep fail at the default tolerance
status: open
opened: 2026-12-26
---


Filed by CIW. All five are in the slow set, and all fail at the default
tolerance on main as it stood before PR 11617 (`6fc7f255a3f`, probe run
52001391231). They fail with the same words on that PR's head (run
51978210555), so it is not their cause. Which merge turned each red was not
looked for.

| test | what it says |
|---|---|
| `geom-brep` `pair_section::spline_implicit::rest_rows::the_stand_off_is_decided_on_the_runs_band` (`rest_rows.rs:583`) | the cylinder, the partner 1.25 ε off: `Escalates` expected; read `Err(Incidence(Undecided { sample: 0 }))`, margin 1.2499938e-9 |
| `geom-brep` `…::rest_rows::a_carried_rim_arc_certifies_at_rest_and_refuses_once_a_surface_stands_off_it` (`rest_rows.rs:197`) | `s = 0.01`, the sphere, the wall a thousand ε off: a refusal off the locus expected; read `Err(Incidence(Decided))`, "the carrier's points are not on the spline chart" |
| `geom-brep` `…::rim_rows::a_rim_within_eps_of_its_partner_certifies_on_either_side` (`rim_rows.rs:581`) | lean 0.06, 1.5 ε off: `Err(Incidence(Undecided { sample: 0 }))` on `SplineChartRead::Foot`, margin 1.500000013e-9 |
| `sweep::all` `spline_subtract_intersect_census::a_wrong_sense_cavity_whose_rays_are_all_set_aside_is_refused_at_the_gate` (`:997`) | every aimed ray set aside: 0 read, 1 expected (`["Ok(Side(Out))", "Ok(Side(Out))"]`) |
| `sweep::all` `a_ruling_lying_on_a_wall::two_rims_the_band_reads_coplanar_are_one_curve_only_within_it` (`:895`) | `k = 80`, `t ∪ b`: an escalation on `ConicBendRead::Bend` expected; read `Err(CurvedPierceUnsupported)` |

The three in `geom-brep` refuse at the edge's incidence on the spline chart,
before the limb each expects.

**2026-12-26, BOXFINISH.** The three in `geom-brep` are red on plain main at
4636965840 too, and were at e3c2872b30, at the default tolerance. In all three
the carrier's incidence on its chart (`ChartIncidence::Spline`,
`SplineChartRead::Foot`) answers ahead of the reading that the row is about. Not
bisected, and not known whether the rows or the order of the checks is what moved.
