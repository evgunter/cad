---
id: main-red-eps-sweep-rows-red-with-the-old-trig-at-1ba48c089a
kind: issue
title: Main red at 1e-12 and 1e-6: eight sweep rows a TESSLIE sweep found red or moved, each the same with origin/main's trig.rs (PR 8835)
status: open
opened: 2026-12-13
priority: P2
cost: M
---


Found by TESSLIE's `tesslie/prism-corner-eps` lane (PR 8835) while
sweeping `sweep` at ε 1e-12 and 1e-6: `--profile ci` plus every test in
the 28 files that carry `pinned_red` rows, in a local debug build on
the PR's head over main `1ba48c089a`. Each row below was then run again
on the same tree with origin/main's `crates/geom-brep/src/props/trig.rs`
swapped in (the PR's only source change that could reach it), and does
the same there. None is the PR's. Rows an open item already holds are
listed at the end, not here.

| test | ε | now | red with origin/main's trig.rs on the same tree |
|---|---|---|---|
| `review_4781_r1_probes::review_4781_touch_pairs_every_op` | 1e-12 | a different refusal: the pin wants `DescriptionUncertified { edge: Keyed(EdgeKey(1v1)), … KernelLimit { operand: Cylinder, bound: 1.333925562600302e-12 … extent: 670.8203932499385`; it stops on an unwrap of `Op { source: DescriptionUncertified { edge: Keyed(EdgeKey(5v1)), error: AnalyticRung3(KernelLimit …` (`review_4781_r1_probes.rs:33`). The class is `work/shell/main-red-two-review-4781-rows-refuse-at-limb-2s-kernel-limit-since-5728.md`; the pin's text no longer matches | yes |
| `review_4781_r2_probes::r2_every_same_side_touch_pose_answers_as_a_touch` | 1e-12 | the same as r1 | yes |
| `self_intersection_proves_injectivity::a_cone_cut_a_millionth_and_a_hundred_thousandth_past_a_graze_is_embedded` | 1e-12 | red: `the frustum splits: Reduce(SectionGermsEscalated { vertex: VertexKey(1v1), reading: Line, … margin 1.0441193944279751e-12 …` | yes |
| the same | 1e-6 | red: `the frustum splits: Reduce(CrossingEscalated { edge: EdgeKey(3v1), fault: Pose(InBand { rung: BellyGraze, … margin 1.414213562339976e-6 …` | yes |
| `self_intersection_proves_injectivity::a_folded_oblique_cut_reads_violated_off_its_corners` | 1e-12 | a pin that now passes (`["…the Interval body reads the f64 body's verdict class", "left: \"Violated\"", "right: \"Budget\""]`); see `work/germ/main-red-the-folded-oblique-cut-spends-its-f64-budget-at-1e-12-since-the-posed-belly.md` | yes |
| `self_intersection_proves_injectivity::a_metric_bound_reads_a_violation_past_a_refusal` | 1e-12 | a pin that now passes (`["a refusal is met, and the walk ends after the violation", "refused: 0"]`); see `work/embedwalk/a-metric-bound-meets-no-refusal-on-its-body-at-1e-12.md` | yes |
| `germ_plane_torus_frame::a_general_pose_builds_to_its_volume` | 1e-12 | red: `O1, T ∪ P: builds, got Join(BooleanJoin(RingHoming(Uncrossable(Uncrossable { loop: LoopKey(11v1), edge: EdgeKey(20v1), carrier: Spline }))))` (about 48 min in debug) | yes |
| `a_vertex_on_a_grazing_plane::the_boolean_reads_a_grazing_vertex_against_its_section` | 1e-6 | red: `ψ 3° δ +0.900ε: Some(ClassificationInvariant { what: "a line whose ends straddle a plane face's plane was answered with no crossing strictly inside it and no window" })`; the default-ε instance is `main-red-three-sweep-slow-rows-no-open-row-holds-at-7e8131eb` (item 1), which states no 1e-6 reading | yes |

## Unmeasured

These were stopped before they finished, so nothing is known of them at
that ε:

- `verbs_germarms2::the_fenced_poses_keep_their_own_outcomes`, 1e-12, past 20 min;
- `verbs_cylcyl_r1_review_probes::every_reachable_crossing_pose_refuses_typed_or_answers_correctly`, 1e-12, past 24 min;
- `self_intersection_proves_injectivity::a_cone_cut_a_thousandth_past_a_graze_is_embedded…`, 1e-6, past 50 min in debug;
  it finishes at opt-level 1 (2026-12-26, below).

At 1e-6 the sweep also left out `cylinder_sphere_frame`, `germ_plane_torus_frame`,
`verbs_germarms2` and `verbs_cylcyl_r1_review_probes`, and at 1e-12
`cylinder_sphere_frame`.

## Red in the same sweep, already held

- `section_end_poses::a_section_end_at_the_band_edge_refuses_as_the_inputs_at_the_split_and_its_lever_builds`, 1e-12 (`SquareToAxis`, margin 1.0000000000001e-12): `work/sectcone/conic-pairs-on-the-value-moved-two-band-edge-refusals-and-boss-unions-section.md`. Judged right and re-stated in PR 9526 (2026-12-17); the row passes at 1e-12 there.
- `a_plane_moved_to_a_cone_apex::a_cap_moved_off_a_frustum_wedge_apex_plans_its_wall_edge`, 1e-12 and 1e-6 (`offset_moved_edge_in_region`): `work/embedcone/the-apex-census-rows-that-still-refuse-read-cells-short-of-or-off-the-apex.md`.
- `cone_operand_rows::an_oblique_rod_and_a_tilted_cone_inside_or_clear_build_their_closed_forms`, 1e-12 and 1e-6 (`FallbackExtentUnsupported`): `work/germ/an-oblique-rod-clear-of-a-cone-refuses-the-extent-scan-at-1e-12.md`.
- `a_vertex_on_a_grazing_plane::the_split_reads_a_grazing_vertex_against_its_section`, 1e-6 (`2 section ends found no partner`): `work/quad/two-volume-pads-pass-their-ceilings-at-the-default-eps.md` names it.
- `self_intersection_proves_injectivity::a_narrow_sector_of_a_thin_rod_holds_cheaply_as_built_and_holds_turned`, 1e-6 (`ArcDiameterClearance`): `work/embedwalk/the-narrow-sector-rods-profile-does-not-validate-at-1e-6.md`. This one was not run against the old trig: it fails in the `profile` crate's loop validation, and `profile` depends on `geom-core` alone.
- The others R2 named (`a_rod_glued_in_its_bore`, `a_seam_near_a_node`, `parallel_cylinder_join`, the section-end torus row) are held where R2 reported.

## 2026-12-26: the cone cut a thousandth past a graze, at 1e-6

`a_cone_cut_a_thousandth_past_a_graze_is_embedded_in_every_pose` is red
at 1e-6 on main `bbff9690f1`, and takes more than ten minutes: 821 s at
opt-level 1, and 859 s on PR 11711 beside other rows, red alike. Each of
its ten poses reads
`Refused(Budget { stop: Pairs { max_cell_pairs: 65536 }, a: FaceKey(1v3), b: FaceKey(4v5) })`
where the row wants `Embedded`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs:8900`), so
the time is ten pair budgets spent in full. At the default ε it passes
in under 1 s. (ONEROUND)
