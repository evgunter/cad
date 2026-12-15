---
id: the-site-mint-clears-a-face-whose-derived-rows-do-not-certify
kind: issue
title: The site mint, and the sense-flip door, store no rows on a face whose derivation or certificate refuses, so the refusal waits for the finish (C4 against DL5.3)
status: open
opened: 2026-12-13
priority: P2
design: true
cost: E
parent: a-certificates-verdict-selects-what-is-built-at-three-sites
---

Found by the sweep of `a-certificates-verdict-selects-what-is-built-at-three-sites` (2026-12-13), on base `3220734c9`.

`crates/topo/src/pcurves/site.rs` `site_rows`, at its end: `match certify_walked(derived, chart.surface(), band, None) { Ok(rows) => Ok(SiteRows::Mint { .. }), Err(_) => Ok(SiteRows::Clear(every_half())) }`. A face whose derived rows' certificate refuses is left with no rows instead of minted, and the refusal is dropped there; its doc (`site_rows`, "a certification that refuses") calls this C4's licence for a door to drop rows mid-surgery, with the finish completing or refusing the face.

So a certificate's verdict selects what the body holds after the door (rows, or none), though the refusal is met again where the finish re-mints the face. Whether that deferral is DL5.3's case or C4's is the question; if DL5.3's, the site mint would refuse with the certificate's finding (or the door keep it to hand the finish).

Two more arms of the same class:

- `site_rows`, a few lines above: `let Ok(pinned) = walk_cycle(..) else { return Ok(SiteRows::Clear(every_half())) }`. A derivation refusal (`chart_pcurve_over_ends`' `?` inside the walk's item) reaches it, as does a branch that meets no neighbour or a loop that does not close.
- `crates/topo/src/body.rs`, the sense-flip door: `match crate::finish::complete_in_place(&mut out, tol) { Ok(_refused) => {}, Err(_not_closed) => {} }` drops completion's refusals, leaving the face rowless for the flipped body's finish to report.

## Measured, 2026-12-14 (PR 9170's fix pass, head `42b7fc61d` plus a throwaway counter)

This is a design question, not a cleanup: the arms fire on everyday bodies, so changing them moves everyday booleans and splits. A counter logged each arm over `topo`, `sweep` and `geom-brep`: 13,280 tests in a release build with debug assertions, the slow set included.

- The `certify_walked` arm: 2,683 events in 83 tests. The most are `germ_tilted_rod::other_spins_and_steeper_tilts_refuse_at_their_germs` (242), `germ_plane_torus_frame::a_general_pose_builds_to_its_volume` (144), `germ_torus_components::a_drum_against_a_moved_donut_passes_the_germ_mint` (142), `verbs_cylcyl_r1_review_probes::every_reachable_crossing_pose_refuses_typed_or_answers_correctly` (126), `germ_torus_rods::random_rods_through_the_tube_never_answer_a_wrong_body` (105), and the `cylinder_sphere_frame` balls across a cylinder wall (58–69 each).
- The `walk_cycle` arm: 8,297 events in 611 tests. The most are `review_d2_adv_probes` (817, 741), `row_walk_proofs::row_walks_on_a_few_torn_bodies` (217), the `band_*` mixed-chain rows (130–144), and `a_tube_ending_on_a_ball::the_probe_family_ships_no_wrong_body` (130).
- The tour (`demos/tour`, 116 tests): 292 events at the `certify_walked` arm and 2,490 at the `walk_cycle` arm.
- The sense-flip door's dropped refusals: 117 events in 8 tests. All are the face-flip doors' own rows (`the_door_reads_seam_regions_as_tier_3_does`, `sphere_face_flips_are_refused`, `tilted_sphere_pair`, `a_wrap_tip_sits_on_its_faces_chart_singularity`, `pole_slit_tests`).

The review of PR 9170 counted the `certify_walked` arm alone: 14 events in 8 fast-set tests, 66 in the tour, and 710 in 12 slow-set tests.
