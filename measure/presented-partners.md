# MEASUREMENT ONLY — presented-partners re-measure (2026-12-17)

Tree: origin/main 34b8e0033d plus the census door of
embedchart/run-junction-measure-final a9195069a8 (clearance.rs `tmp_gate`,
validate.rs hooks only), and a direct door probe in
review_f7_pole_r1_probes.rs's `assert_refused_on_its_seams` (TMP_GATE).
Dev profile, opt-level 1. `TMP_GATE=1 TMP_LOG=... cargo nextest run -p sweep -p topo --test all -E ...`.

| test | test | solids asked (f64) | verdicts |
|---|---|---|---|
| band_co_requested_boundary::a_ruled_link_co_requested_with_an_annulus_rim_is_metered_at_its_trimline | PASS | 18 | 18 Embedded |
| band_co_requested_boundary::the_co_requested_rod_refuses_and_carves_on_its_closed_form_clearance | PASS | 72 | 72 Embedded |
| axis_lap::laps_off_the_rulings_build_at_the_analytic_volume | PASS | 20 | 20 Embedded |
| join_pierce_runs_sweep::an_edge_split_on_the_corner_keeps_its_bits | PASS | 32 | 32 Embedded |
| join_pierce_runs_sweep::an_island_face_pinched_to_its_holes_ring_stays_its_own_face | PASS | 35 | 29 Embedded, 6 Crosses(Coincidence) |
| join_rc_probes::reflex_corner_a_hair_off_flush_passes_its_own_census | PASS | 31 | 31 Embedded |
| review_f7_pole_r1_probes::p3_inset_coplanar_patch_still_refuses | PASS | 0 via validate | door not reached: `topo::geometric` refuses (MergeableFacesAtRest, plus ScaffoldAtRest unrested) |
| review_f7_pole_r1_probes::p4_mixed_pair_refuses | PASS | 0 via validate | same |

No refusal at the door on any of the 8. The 6 Crosses (pinched island):
    TMPGATE test=join_pierce_runs_sweep::an_island_face_pinched_to_its_holes_ring_stays_its_own_face door=validate f64 solid=SolidKey(2v1) faces=9 verdict=Crosses(Coincidence { faces: (FaceKey(8v1), FaceKey(16v1)), stations: [(0.5, 1.0000000000000002), (-0.5, 1.0)], distance: 4.440892098500626e-16 })
    TMPGATE test=join_pierce_runs_sweep::an_island_face_pinched_to_its_holes_ring_stays_its_own_face door=validate f64 solid=SolidKey(1v1) faces=17 verdict=Crosses(Coincidence { faces: (FaceKey(2v1), FaceKey(11v3)), stations: [(-4.2474382436772165e-16, -3.492734005256003e-16), (-4.0792344410114654e-16, -3.7237156548075302e-16)], distance: 1.391105462616079e-15 })
    TMPGATE test=join_pierce_runs_sweep::an_island_face_pinched_to_its_holes_ring_stays_its_own_face door=validate f64 solid=SolidKey(2v1) faces=9 verdict=Crosses(Coincidence { faces: (FaceKey(8v1), FaceKey(16v1)), stations: [(0.5, 1.0000000000000002), (-0.5, 1.0)], distance: 4.440892098500626e-16 })
    TMPGATE test=join_pierce_runs_sweep::an_island_face_pinched_to_its_holes_ring_stays_its_own_face door=validate f64 solid=SolidKey(1v1) faces=17 verdict=Crosses(Coincidence { faces: (FaceKey(2v1), FaceKey(11v3)), stations: [(-4.2474382436772165e-16, -3.492734005256003e-16), (-4.0792344410114654e-16, -3.7237156548075302e-16)], distance: 1.391105462616079e-15 })
    TMPGATE test=join_pierce_runs_sweep::an_island_face_pinched_to_its_holes_ring_stays_its_own_face door=validate f64 solid=SolidKey(2v3) faces=9 verdict=Crosses(Coincidence { faces: (FaceKey(8v1), FaceKey(16v1)), stations: [(0.5, 1.0000000000000002), (-0.5, 1.0)], distance: 4.440892098500626e-16 })
    TMPGATE test=join_pierce_runs_sweep::an_island_face_pinched_to_its_holes_ring_stays_its_own_face door=validate f64 solid=SolidKey(1v1) faces=17 verdict=Crosses(Coincidence { faces: (FaceKey(2v1), FaceKey(11v3)), stations: [(-4.2474382436772165e-16, -3.492734005256003e-16), (-4.0792344410114654e-16, -3.7237156548075302e-16)], distance: 1.391105462616079e-15 })

p3/p4 probe lines:
    TMPGATE test=[p4] mixed pair door=unrested f64 faces=8 no-geometric=[ScaffoldAtRest { edge: EdgeKey(13v3) }, ScaffoldAtRest { edge: EdgeKey(14v1) }, ScaffoldAtRest { edge: EdgeKey(15v1) }, ScaffoldAtRest { edge: EdgeKey(16v1) }, ScaffoldAtRest { edge: EdgeKey(17v1) }, ScaffoldAtRest { edge: EdgeKey(
    TMPGATE test=[p3] inset-patch operand door=unrested f64 faces=7 no-geometric=[ScaffoldAtRest { edge: EdgeKey(13v3) }, ScaffoldAtRest { edge: EdgeKey(14v1) }, ScaffoldAtRest { edge: EdgeKey(15v1) }, ScaffoldAtRest { edge: EdgeKey(16v1) }, MergeableFacesAtRest { edge: EdgeKey(13v3), faces: [FaceKey(7v
    TMPGATE test=[p4] mixed pair door=rested f64 faces=8 no-geometric=[MergeableFacesAtRest { edge: EdgeKey(13v3), faces: [FaceKey(7v1), FaceKey(1v1)] }, MergeableFacesAtRest { edge: EdgeKey(14v1), faces: [FaceKey(7v1), FaceKey(1v1)] }, MergeableFacesAtRest { edge: EdgeKey(15v1), faces: [FaceKey(7v1), F
    TMPGATE test=[p3] inset-patch operand door=rested f64 faces=7 no-geometric=[MergeableFacesAtRest { edge: EdgeKey(13v3), faces: [FaceKey(7v1), FaceKey(1v1)] }, MergeableFacesAtRest { edge: EdgeKey(14v1), faces: [FaceKey(7v1), FaceKey(1v1)] }, MergeableFacesAtRest { edge: EdgeKey(15v1), faces: [FaceKe
