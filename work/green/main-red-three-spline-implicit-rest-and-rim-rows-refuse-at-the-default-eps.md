---
id: main-red-three-spline-implicit-rest-and-rim-rows-refuse-at-the-default-eps
kind: issue
title: main red: three geom-brep spline × implicit slow rows (two rest_rows, one rim_rows) refuse at the default ε on main 5d139d5d23
status: open
opened: 2026-12-26
priority: P2
cost: M
---


## Finding

Met by SECTCONE's `sectcone/pair-own-reach` (PR 11236): CI's slow set
(run 51983088632, job 160724664604) runs every row of the files that PR
edits, `geom-brep`'s `pair_section` rows among them. Three of them are
red there, and each is red the same way on main `5d139d5d231` alone
(a local dev build of that commit, at the default ε). That PR changes
nothing these pairs read: a spline × implicit pair goes on through
`pair_section` with the same ball.

- `pair_section::spline_implicit::rest_rows::a_carried_rim_arc_certifies_at_rest_and_refuses_once_a_surface_stands_off_it`
  (`rest_rows.rs:197`): "s = 0.01, the sphere, the wall a thousand ε
  off: the arc refuses as off its locus", reading `Incidence(Decided {
  chart: Nurbs, carrier: Nurbs, why: "the carrier's points are not on
  the spline chart (a sample's distance from its control hulls is past
  the band)", margin 1.0e-6 })`.
- `pair_section::spline_implicit::rest_rows::the_stand_off_is_decided_on_the_runs_band`
  (`rest_rows.rs:583`): "the cylinder, the partner 1.25 ε off:
  Escalates expected", reading `Incidence(Undecided { cause:
  Indeterminate { margin 1.25e-9, predicate ChartIncidence::Spline } })`.
- `pair_section::spline_implicit::rim_rows::a_rim_within_eps_of_its_partner_certifies_on_either_side`
  (`rim_rows.rs:581`): "lean 0.06, 1.5 ε off", reading
  `Incidence(Undecided { cause: Indeterminate { margin 1.5e-9,
  predicate SplineChartRead::Foot } })`.

The first two rows are named in
`work/sectarms/a-curved-partners-arc-is-imaged-at-rest-no-finer-than-the-mints-finest-rung.md`,
and `the_stand_off_is_decided_on_the_runs_band` in
`work/sectarms/a-rim-arc-standing-off-its-wall-misses-its-own-corner-at-1e-12.md`
(at 1e-6 there); neither files these default-ε reds on main. Not
bisected. (SECTCONE implementer, pair-own-reach)
