---
id: presented-partners-the-carrier-arm-still-does-not-sign-at-a-cylinder-or-plane-corner
kind: issue
title: Eight census tests whose refusing pair has a reflex or lone-clip corner and a presented partner still refuse once the carrier's rate is read square to its axis, for causes not traced
status: closed
opened: 2026-11-22
priority: P2
cost: M
closed: 2026-12-17
branch: embedchart/presented-partners
pr: 9540
---


## Finding

Found by EMBED's lane `embed/iso-end` (2026-11-22). With the cylinder and cone carriers' rate read square to the axis, the carrier arm reads a reflex or lone-clip corner against the partner's presentation. These tests keep a refusing pair at such a corner, and their partner is presented, but the arm still does not sign it; the cause is not traced.

**Cylinder bucket (3).** In the two `band_co_requested_boundary` rows the reflex face's carrier read along the partner's zero side is not zero (`zero_on=false`, Cylinder/Cylinder). In `axis_lap` no side read is printed at all.

Measured on `embed/iso-end-measure2` (`origin/embed/gate-measure` @ `ebb2e6f8e` plus `embed/iso-end`'s diff), where each refusal is the same pair, test by test, as on the trace run that named the exits (`embed/iso-end-measure` @ `030c75763`, `CV_TRACE`).

- `sweep::all band_co_requested_boundary::a_ruled_link_co_requested_with_an_annulus_rim_is_metered_at_its_trimline`
- `sweep::all band_co_requested_boundary::the_co_requested_rod_refuses_and_carves_on_its_closed_form_clearance`
- `sweep::all axis_lap::laps_off_the_rulings_build_at_the_analytic_volume`

**Plane/plane departure census (5).** The pair holds a reflex lean on one face and the partner is presented. In four of them no carrier side read is printed. In `p4_mixed_pair_refuses` the partner's span is 0.00195 and its departure straddles zero. These were measured on main `a29fd3695` with the trace prints on `embed/iso-end-measure`.

- `sweep::all join_pierce_runs_sweep::an_edge_split_on_the_corner_keeps_its_bits`
- `sweep::all join_pierce_runs_sweep::an_island_face_pinched_to_its_holes_ring_stays_its_own_face`
- `sweep::all join_rc_probes::reflex_corner_a_hair_off_flush_passes_its_own_census`
- `topo::all review_f7_pole_r1_probes::p3_inset_coplanar_patch_still_refuses`
- `topo::all review_f7_pole_r1_probes::p4_mixed_pair_refuses`

## Closed by `embedchart/presented-partners` (2026-12-17)

Re-measured on main `34b8e0033d` through the census door (harness of
`embedchart/run-junction-measure-final` `a9195069a8`, clearance.rs and
validate.rs only; probes and the full log on
`embedchart/presented-partners-measure` `b64377e884`,
`measure/presented-partners.md`). None of the eight refuses at the door
any more, so there is nothing left for the carrier arm to sign:

| test | solids asked (`f64`) | verdict |
|---|---|---|
| `band_co_requested_boundary::a_ruled_link_…_at_its_trimline` | 18 | 18 `Embedded` |
| `band_co_requested_boundary::the_co_requested_rod_…_clearance` | 72 | 72 `Embedded` |
| `axis_lap::laps_off_the_rulings_build_at_the_analytic_volume` | 20 | 20 `Embedded` |
| `join_pierce_runs_sweep::an_edge_split_on_the_corner_keeps_its_bits` | 32 | 32 `Embedded` |
| `join_pierce_runs_sweep::an_island_face_pinched_to_its_holes_ring_stays_its_own_face` | 35 | 29 `Embedded`, 6 `Crosses` |
| `join_rc_probes::reflex_corner_a_hair_off_flush_passes_its_own_census` | 31 | 31 `Embedded` |
| `review_f7_pole_r1_probes::p3_inset_coplanar_patch_still_refuses` | — | not asked |
| `review_f7_pole_r1_probes::p4_mixed_pair_refuses` | — | not asked |

The pinched island's six `Crosses` are `Coincidence`s, at most
`1.4e-15` apart, in the three solids where the island's outer loop and
the near face's ring pass the hole corner at two vertices on one point
key. A boundary through one point twice is not injective, so `Crosses`
is the truth there, not a missed certificate (read from the fixture's
own docs, not traced to the 3D point).

p3 and p4 never reach the question on main. Asked directly
(`topo::geometric` then `clearance::embedded`, measure branch only),
`topo::geometric` refuses both bodies before the door, at
`MergeableFacesAtRest` on the coplanar patch's ring (and
`ScaffoldAtRest` before the seams are rested). These are the
non-maximal faces the two tests pin as refused, so no certificate is
owed.

What moved them since 2026-11-22 was not bisected. The corner reading
changed in PRs 9408, 9422, 9443, 9461, 9466 and 9472 over that span.
