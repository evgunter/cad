---
id: suite-rows-compare-a-resolution-sized-volume-against-a-fixed-window
kind: issue
title: Suite rows compare a pinned_resolution volume's midpoint against a fixed window instead of asking the comparison as a predicate
status: open
opened: 2026-12-15
priority: P3
cost: H
refs: [a-plate-rod-slab-unions-volume-reads-1-3e-7-off-its-closed-form-since-widest-first]
---


## What

`[tolerance.measure]`: a consumer that compares a measured result
"passes that comparison as its predicate instead". Many suite rows
read `topo::test_support::pinned_volume(..).volume`, a midpoint sized
by `pinned_resolution` (1024·ε of mean displacement over the whole
surface), and assert it within a fixed window of a closed form or a
pin. Where the window is narrower than `resolution · A / 3`, the row
asks more than its question bought. It passes only while round 0, or
the walk's surplus, happens to land closer, and it goes red when the
allocation moves without anything going wrong.
`union_fold_face_face_touch`'s slab rows were one such case (closed
row `a-plate-rod-slab-unions-volume-reads-1-3e-7-off-its-closed-form-since-widest-first`):
since PR 7884, a 1e-7 window against a ~1.8e-5 promise.

## Hit list (shape, not symbol)

`rg -n pinned_volume crates/*/tests` (origin/main a41ea9fd6c): 629
call sites in 334 files. The most hits are in `sweep/tests/pi_seam_and_kiss_through_the_boolean.rs`
(15), `topo/tests/a_keel_on_the_floor_subtracts_as_a_slit.rs` (12),
`step-import/tests/review_probes.rs` (12), `topo/tests/three_solids_on_one_line.rs` (8)
and `sweep/tests/review_m5_pr9_boss_probe.rs` (8). Only 4 test files use
`assert_volume_near`, the bracket-aware comparison. The hits are not triaged:
many compare with a window wide enough for the promise, or are
determinism checks of one body read twice, and those are in contract.

**Blind spot:** rows that call `mass_properties` with a resolution
directly, or `volume_at`, and then compare the midpoint. Those calls
do not spell `pinned_volume`.

## Owed

Triage the hits. For each row whose window is under
`resolution · A / 3`, ask the comparison as `Settle::Contains`
(within `2·K·ε·A`, the nearest claim the funnel decides) or widen it
to what the resolution promises. A shared Contains door in
`topo::test_support` would serve the converted rows; the slab rows'
file-local `volume_holds` is the shape.

## The pad-ceiling shape (2026-12-15, `quad/pad-ceilings`)

This is the same contract question asked of the pad rather than the
midpoint. A row reads a volume at `pinned_resolution` and holds its
`volume_pad` under a ceiling that is fixed or scaled by ε but not by
area, while a met reading promises only `len·A/2`.

Two such rows went red at PR 7884 and were rewritten in
`two-volume-pads-pass-their-ceilings-at-the-default-eps`:
`cert5_offgrid_knot_rational`'s `row` and
`a_vertex_on_a_grazing_plane`'s split.

**Hit list** (origin/main `78dbf2472c`). Searched with
`rg 'volume_pad\s*(<|<=)|pad_ceiling|PAD CEILING'` over
`crates/*/tests` and `demos`, then with a second pass for `pad < <literal>`
and enclosure widths `hi − lo` compared against a ceiling.

- **Scaled by area, in contract:**
  - `m8_3_rational_volume`'s PAD CEILING (`resolution_pad`);
  - `cylinder_sphere_frame::pad_ceiling(area)` and its users:
    `verbs_cylsph_opening`, `a_ringed_wall_divided_by_a_carried_chord`,
    and `a_closed_conic_in_the_partners_face`'s frame row;
  - `step-import`'s `nurbs_import` (`512·ε·A`).
- **One reading's pad against another's, in contract:**
  - `sign_walk_plus_v`;
  - `a_continuation_spends_its_budget_past_the_gates_rounds`;
  - `a_lofted_lens_blade_certifies_its_sign`;
  - `demos/tour/src/teapot.rs`'s spout gate.
- **Fixed or ε-scaled, not triaged** (out of contract only where the
  ceiling is under `len·A/2` and the pad comes from quadrature):
  - `band_planar_cut_off::pad_ceiling` and its users:
    `band_one_cycle_members`, `band_planar_mitre`,
    `band_planar_consume`, `band_planar_cut_off_interval`,
    `band_concave_bar`, `band_turn_overrun_fillet` and
    `blend_recourse_followability`;
  - the `pad_ceiling` helpers in `a_cone_with_a_ball_or_a_cone_in_every_order`
    and `band_apart_partners_on_a_steep_ellipse`;
  - `a_closed_conic_in_the_partners_face::ellipse_pad_ceiling`;
  - `continuation_pose::PAD_CEILING`;
  - the guards in `a_partner_across_a_lofted_wall_is_joined_on_its_section_value`
    and `topo`'s `a_seamless_pipe_cut_by_an_oblique_plane_measures`;
  - literal ceilings in `encl_curved_loft_shell`, `m8_14_long_turn_sweep`,
    `m7_skin_integral`, `m6_loft_body`, `verbs_tubewall_r1_probes`,
    `germ_sphere_no_crossings`, `m5_s13_pips`, `band_mixed_vertex`,
    `band_mixed_corner`, `band_mixed_corner_odd_plus_one` and
    `a_ball_resting_at_a_point_builds_its_closed_forms`;
  - `editor-core`'s `coincidence_door`, `m5_pr11_corpus_curved` and
    `m10_9_r2_probes_interval::r2_evidence_pad_ceiling_with_the_tangency_passed`;
  - `demos/tour`'s `projectbox` and `skinned` (`PRISM_PAD_MAX`).

**Blind spot:** a ceiling reached through a helper whose name and body
spell none of `pad`, `ceiling` or `volume_pad`, such as a bracket
returned by a test-local reader and compared under another name. These
patterns cannot see it.

## 2026-12-26: how far a midpoint stands at ε 1e-6 (ONEROUND)

A review found a ball × frustum union that misses `|A| + |B| − |A ∩ B|` by
6.4e-4 at ε 1e-6, and asked whether the body is wrong. It is the quadrature.
Of the general-pose balls and frusta drawn from three seeds, 27 measured with
a pad, and each missed within its pads, 19 of them pads past 1e-3 (a miss of
6.4e-4 in a pad of 1.1e-2; the widest miss 5.8e-3 in 1.0e-2). Ten of them
measured again at a resolution of 2e-5 m in place of 1.024e-3 miss by at most
6.1e-5, again each within its pad. A row that asks the sum of midpoints at
1e-6 for more than its pads asks for what was not measured.
