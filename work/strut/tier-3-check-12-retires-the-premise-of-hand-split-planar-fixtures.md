---
id: tier-3-check-12-retires-the-premise-of-hand-split-planar-fixtures
kind: issue
title: Tier 3's check 12 refuses hand-split planar fixtures that rows in sweep's tests take as valid at rest
status: open
opened: 2026-11-30
priority: P1
cost: M
---



Found by STRUT's U2 lane, which makes tier 3 check maximal faces (check 12, Ev's ruling 1 on PR 7891).

## What

Check 12 refuses two planar faces either side of an edge that the merge's own test reads as one plane facing one way. Several sweep test rows build such a body by hand and use it as a VALID input to another door. These are fixtures, not doors: no door ships these bodies, and none of them can be fixed by a merge at a door. Their premise, a planar face split by an edge at rest, is now invalid at rest. At f64 on the U2 branch:

- `sweep/tests/common/latitude_seam.rs` `door_cavity` on the drum whose cap carries a hand-planted ring (`ring_on_cap`). `cavity tier 3: NotFinished { MergeableFacesAtRest { edge: 1v3, faces: [2v1, 1v3] } }`. That reds `revert_periodic_wrap::periodic_charts_whose_loops_wind_nothing_report_only_the_complement`, the five `revert_plane_charts::*` drum rows, `shell9_probe::drum_reverted_cavity_re_certifies_and_the_void_door_takes_it`, `shell9_probe::drum_reverted_plane_circle_image_is_the_one_a_fresh_derivation_gives` and `shell9_r1_probes::r1_drum_reverted_cavity_alone`.
- `shell7_seam_corner::a_collinear_cap_vertex_drum_shells_to_its_closed_form`: the same ring on the cap. `operand: Err([MergeableFacesAtRest { edge: 1v3, faces: [2v1, 1v3] }])`. The wall variant (a ring on the cylinder) is curved and stays legal.
- `fillet_h5_r2_probes::a_finished_pinched_host_refuses_at_the_one_edge_rim_door`: the pinched disc's hand-built triangle on its plane. `the pinched disc finishes, got NotFinished { MergeableFacesAtRest … }` on three edges.
- `topo/tests/neighbours_across_a_closed_edge.rs` `an_nary_refusal_cites_the_circle_on_the_discs_member` (VGEOM, landed on main while U2 was open): it finishes a disc planted in a top to hand it to `nary_boolean`. `the disc in a top is not a finished body: NotFinished { MergeableFacesAtRest { edge: 13v3, faces: [1v1, 7v1] } }`. Its two-operand twin is re-pointed in U2's PR to the operand gate (`test_support::maximal_faces_gate`). The n-ary door takes only finished members, so its member-tagged site needs a refusal a finished member can raise.
- `offset_restates_a_neighbour_chart_rim::the_planar_door_keeps_a_seams_image_at_rest_and_with_its_plane_moving`: `bow 0, top 0: tier-3 valid: Err([MergeableFacesAtRest { edge: 13v1, faces: [1v1, 7v1] }])`.

## Owed

Each row needs a fixture that keeps what it probes, such as a plane chart image, a one-surface vertex or a pinch, on a body that is maximal at rest. That means a curved host, or the split carried by a real feature, not by an edge across one plane. The alternative is to retire the row where the ruling retires its subject. U2 did not weaken the check to keep these green, and did not rewrite these rows. They are reported in its PR.
