---
id: main-red-five-slow-rows-fail-before-the-escalation-pr
kind: issue
title: main red: five slow-set rows of geom-brep and sweep fail at the default tolerance
status: closed
opened: 2026-12-26
closed: 2026-12-28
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

## Closed (GREEN, lane B, round 12)

Each run on main `8d9204a1f14` and bisected locally over main's merges from `977a256b55` (all five green there) at the default ε.

- **The three in `geom-brep`, re-blessed.** All three turned at CURVE's PR 11579 (`37b2fd3dc39`, "An edge off its spline wall is refused as off it, not as a limit of the kernel"; green at `e976b58002a`). That PR ranks what either surface of an edge's pair shows: a read that shows the curve off a surface first, then the lane's own definite refusal, then a read that shows it in the band of a surface, then nothing proved. Each row's new reading is that ranking: the wall a thousand ε off now ends off its wall (`Incidence`, decided past the band); the partner 1.25 ε off and the rim 1.5 ε off end on an in-band incidence read, which outranks the on-locus limb's escalation. So each row accepts the read PR 11579 ranks first, with that reason beside it (`rest_rows.rs`, `rim_rows.rs`); every other case of each row is as it was. All three pass at 1e-9, 1e-6 and 1.37e-12.
- **`spline_subtract_intersect_census::a_wrong_sense_cavity_whose_rays_are_all_set_aside_is_refused_at_the_gate`**: turned at NEWVERBS's PR 10374 (`6ca31ed8e1a`, "A section sweeps along a screw"; green at `fd46e8799ba`). Red at the default ε and 1e-6, green at the least. Not mentioned by the PR, so pinned at main's reading on NEWVERBS's `a-wrong-sense-cavity-reads-no-ray-set-aside-since-pr-10374` (P2).
- **`a_ruling_lying_on_a_wall::two_rims_the_band_reads_coplanar_are_one_curve_only_within_it`**: turned at SECTARMS's PR 10706 (`3dbc1d86467`, "An edge of a glued face lies on its partner by the glue's record"; green at `faff07abfb6`). Red at every ε: an unsupported curved pierce at the default ε and 1e-6, and at the least ε an escalation on the curves' meeting where the row expects the conic's bend. Not mentioned by the PR, so pinned at main's reading on SECTARMS's `two-coplanar-rims-refuse-as-an-unsupported-curved-pierce-since-pr-10706` (P2).

None of it traces to nearpoint.
