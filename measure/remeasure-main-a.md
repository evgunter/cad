# EMBEDCHART re-measure on MAIN, lane a

Tree: `origin/main` at `6bc8d9a623`, merged (by merge) into
`origin/embedcorner/remeasure-main` (`1cafa94f3`), whose `MEASUREMENT ONLY:`
commits are the harness. This lane added no harness code. Never merged.

## Summary

| # | row | status | counts |
|---|---|---|---|
| 1 | `coaxial-walls-glued-across-a-circle-read-one-side-with-no-zero` | HOLDS | 27 tests: the bushing, 24 census corpus rows, 1 renamed, 1 substitute; every bushing ask `Embedded`; 3 census witnesses gone |
| 2 | `zero-of-reads-local-where-a-shared-vertex-is-the-corner-of-no-one-clip-pair` | PARTIAL | 4 tests: 2 hold, 2 MOVED (`present_chart_in`'s `sides_are_the_faces`) |
| 3 | `vacuous-reads-a-cell-at-a-corner-local-at-every-depth` | PARTIAL | 18 tests: 14 hold, 3 SAME (corner shape), 1 MOVED |
| 4 | `a-shared-vertex-the-chart-holds-on-one-clip-only-reads-no-zero` | PARTIAL | 53 tests. Four shapes + iso-end pair: 8 SAME, 1 hold; fillet modules (22): 4 SAME, 10 hold, 8 other exits; earlier-cut tests: 7 hold, 2 MOVED; 13 more of the modules' tests: 3 hold, 10 other exits |

## How the question was asked

- **The door** is EMBEDCORNER's port (`measure/remeasure-main.md`, "How the
  question was asked"): under `TMP_GATE` every solid finished at rest is
  asked `clearance::embedded` (strict bound, depth 40, 65,536 pairs) at its
  own scalar, printed (`TMPGATE`), never acted on; each refusal prints
  `TMPREFUSE` with its site (`refuse`, `budget`, `distance`), depth and the
  last `departure` call's note (`BOTH-STUCK`, `split:unpresented`,
  `split:unparted`, each face's presentation, `Structural@line` /
  `Local@line`). Lines are resolved to their function by a script over this
  tree's `injective.rs`: 2876 is `present_chart_in`'s
  `!sides_are_the_faces(..)` return, 4855 `beside_curve`'s unread-corner
  arm, 4864 `beside_curve`'s last arm, 7101 `graph`, 5838 `present_corner`,
  4326 `present_plane`.
- **Build**: dev profile with `CARGO_PROFILE_DEV_OPT_LEVEL=1` (the brief's
  OOM warning for release `sweep`/`editor-core`), this lane's own target
  dir. `editor-core`, `sweep`, `step-import`, `mesh`, `viewer` `all` test
  binaries 28m20s cold; `topo --lib` 11m37s. Tests run from the built
  binaries directly (`--exact --nocapture`, 4 threads; 3 for the corpus).
- **Witnesses** enumerated from the census
  (`measure/gate/census-c2a0c41f40.json` on `origin/embed/gate-measure`),
  as each section says. Counts are of asks (a body is asked as often as an
  op finishes it).
- Per-row tables of asks and exits: `measure/remeasure-main-a/r*.summ`.

## 1. `coaxial-walls-glued-across-a-circle-read-one-side-with-no-zero` — HOLDS

Enumerated: every census row whose refusal is the bushing's
(`Uncertified { a: 1v19, b: 3v1, Edge(20v5), Departure }`): 29 tests, 25
`editor-core::all` and 4 `viewer::all` (the row's "20 tests" is the
traced subset of these). Four of the 29 are not in this tree under their census names:
`m10_p_fence::the_corpus_evaluation_is_bit_identical_at_f64`,
`perf12_census_goldens::the_at_rest_census_verdicts_are_goldened_bit_exact`
and `viewer review_pick_r2::the_certified_determinant_refuses_no_genuine_crossing_over_the_corpus`
are gone; `perf2_name_keying_differential::every_corpus_documents_name_tables_and_persisted_text_are_pinned`
is now `…::every_corpus_documents_names_read_back_and_its_persisted_text_is_pinned`,
run in its place, with `m10_p_fence::the_corpus_evaluation_at_interval_has_the_f64_outcomes`
(the module's corpus row that does exist, which asks at both scalars).
Every test passes. Unit rows: `injective::presentation_rows::two_walls_glued_across_a_circle_of_two_arcs_certify_beside_its_joint`
and `a_face_through_the_unshared_arc_of_a_side_is_not_certified` pass as
pinned.

| witness | asks | exit |
|---|---|---|
| `coincidence_door::a_bushing_stacked_on_its_own_axis_glues_its_walls` | 4 E (f64) | — (the 10-face, 6-cylinder solid: 29 candidates, 10 pairs certified, **0 splits**) |
| 21 editor-core corpus rows (`corpus_finish_count`, `docm5_subject`, `edit_placement_corpus_bits`, `intent_s2_c_world`, `lib_g16_corpus_name_digests`, `m10_di_dual_corpus` 4, `m10_p_fence` (ids masked), `m10_p_lift`, `m4_pr6_roundtrip`, `m4_pr8_corpus` 3, `name_words_corpus`, `names_verbatim_edge_evaluator` 2, `perf12_census_bvh_diff`, `r1_dual_probes`, `r2_m10_di_probes`) | 585–1,098 each, all E (f64) | — |
| 3 viewer `display_budget` rows | 641 each, all E | — |
| `perf2…names_read_back…` (renamed) | 585 E | — |
| `m10_p_fence::the_corpus_evaluation_at_interval_has_the_f64_outcomes` | 723 E f64; 453 E, 1 R Interval | the one refusal is not the bushing: a 28-face solid, cylinder `24v1` `Of(Side)` against sphere `26v3` `Of(Corner)` across `39v3`, `Uncertified { SecondOrder }` at depth 10 |

Wall time: editor-core corpus 232 s, viewer 35 s, the two substitutes 39 s
(3 and 2 threads, opt-level-1 dev build).

**Cause.** The row's cause describes no exit on main: the bushing certifies
in every witness, as the collinear-cover lane measured with PR 7322 merged
(the cover reading a periodic edge's range on the cell's own sheet). On
this tree its solid certifies with no split at all, where the row's
measurements reached depth 40; and it is asked 4 times, not 10. Why the
body now certifies at depth 0 (whether the circle is still two arcs, or the
document builds fewer finishes) was not traced.

## 2. `zero-of-reads-local-where-a-shared-vertex-is-the-corner-of-no-one-clip-pair` — PARTIAL (2 hold, 2 MOVED)

Enumerated by name: the row's traced test, its candidate second instance,
and the two `embed/iso-end` census tests it lists. All four tests pass.
`f64` only (none asks at `Interval`). Sweep 4 tests 4 s.

| witness | asks | exit |
|---|---|---|
| `germ_circle_torus::a_coaxial_seam_on_the_torus_is_placed_by_its_arc` | 5 E, 3 R | torus `3v1` against `4v3` / `7v3` / `5v5` across `16v1`/`17v1`/`18v1`, `budget` depth 40, `split:unpresented`: one torus `Of(Side)`, the other **`Local` at `present_chart_in`'s `sides_are_the_faces`** (cell `u ∈ (π/4, π/4 + 7.7e-4)`, `v ∈ (−0.5246, −0.5216)`), 1 near edge, 1 near vertex — **MOVED** |
| `germ_plane_torus_chord::tangs_tube_on_a_latitude_builds_its_true_body` | 20 E | — (was 3 refused) |
| `a_minted_vertex_on_a_curved_face::a_wedge_on_the_ruling_answers_every_op_in_both_slots` | 27 E | — |
| `parallel_cylinder_join::a_seam_lying_on_the_other_wall_joins_along_the_carried_ruling` | 22 E, 6 R | (4) cylinder `3v1` `Of(Past)` against cylinder `4v1` **`Local` at `sides_are_the_faces`**, across `4v1`, depth 40; (2) plane `2v1` `Structural` at `beside_curve`'s unread-corner arm against cylinder `4v3` `Local` at `sides_are_the_faces` — **MOVED** |

**Cause.** `zero_of` is no exit in any witness: no refusing cell reaches
it. The two that refuse stop one check earlier, in `present_chart_in`,
where `sides_are_the_faces` finds a clip's edges do not cover the cell's
side beside the shared vertex (the cell sits at the end of the clip's edge,
`u = π/4` on the torus, `u = π` on the cylinder). So the row's cause, a
loose vertex at no clip corner read `Local` by `zero_of`, describes no exit
on main; the exit is the cover at a clip's end, the shape of row 3's
corner and of row 4's lone clip's end.

## 3. `vacuous-reads-a-cell-at-a-corner-local-at-every-depth` — PARTIAL (14 hold, 3 SAME, 1 MOVED)

Enumerated as the row's last two measurement sections scoped it: the
census's 13 `Cylinder/Torus` Departure rows, its 1 `Torus/Cylinder`
Departure row (the coaxial stage-6 unions), and the 4 corner-shape tests
of the 11 plane/torus Boolean rows (the other 7 were moved to
`curved-presentation-reads-plane-and-cylinder-images-only` and are not
measured here). Sweep 16 tests 31 s.

| witness | asks | exit |
|---|---|---|
| 11 sweep cylinder/torus rows (`blend_bore_two_rims` 3, `blend_value_decided_rows`, `closed_chain_junctions` 3, `review_closed_chain_junctions_r1/r2_probes` 3, `rim_of_structural_review_probes`) and `tangs_tube_on_a_latitude` | all `Embedded` (3–152 asks each) | — |
| `step-import tier_gate::every_corpus_import_passes_the_shared_gate` | 44 E, 5 R | **test FAILS** before the corpus ends (below). Its 5 refusals are free-form/plane bodies (`Nu`+`Pl`, and one all-plane 14-face body), none cylinder/torus; the rim refusal is gone among the asks made |
| `editor-core coincidence_door::the_coaxial_stage6_unions_are_green_at_f64_on_their_coaxial_rows` | 46 E f64, 16 E Interval | — |
| `germ_plane_torus_chord::a_bar_on_the_donuts_meridian_plane_builds_its_true_body` | 11 E, 9 R | plane `Of(Curve)` against torus **`Local` at `sides_are_the_faces`**, depth 40, `split:unpresented`, 1 edge + 1 vertex near; torus cell `u ∈ (0, 1.5e-3)`, `v ∈ (2.7243, 2.7305)`, across the edge's end `2.7300758` — **SAME** |
| `germ_plane_torus_chord::a_box_edge_piercing_a_one_face_torus_builds_its_true_body` | 33 E, 27 R | same exit (torus `7v3`/`10v7`, cell at `u = π/2`) — **SAME** |
| `germ_plane_torus_chord::a_one_face_torus_whose_vertex_lies_on_the_box_face_builds_its_true_body` | 11 E, 9 R | same exit (torus `5v3`/`12v5`) — **SAME** |
| `contact11_torus_chart_l::a_notched_half_donut_answers_its_volume` | 2 E, 1 R | torus `4v1` `Of(None)` against plane `7v5` `Of(Curve)` across `18v1`, depth 40, **`split:unparted`**; torus cell `u ∈ (π/2 − 7.7e-4, π/2)`, `v ∈ (−3.1e-3, 0)`. Not the census pair (`2v1`/`4v1` across `8v1`, the L's notch) — **MOVED** |

**Cause.** The rim bucket's joint reading (PR 7322) holds on main: every
cylinder/torus rim body certifies. The corner shape is what is left, and in
three of its four tests the row's own account still describes the exit:
the torus cell lies past the end of its clip's one edge, and
`sides_are_the_faces` refuses it `Local` at depth 40 (`vacuous` is not
asked, since the cell is inside the clip's line). The notched half donut's
L-notch cell no longer refuses; its one refusal is a presented pair no
separator parts, at another corner of the same torus.

**Broken**: `tier_gate::every_corpus_import_passes_the_shared_gate` panics
at `crates/step-import/tests/tier_gate.rs:1244`
(`halfcap/halfcap_eps6.step`): the refusal message carries
`margin 9.99999999978924e-9` where the table records
`9.999999999789241e-9`. A one-ulp difference in a margin, on this lane's
opt-level-1 dev build; not checked against a release build or CI.

## 4. `a-shared-vertex-the-chart-holds-on-one-clip-only-reads-no-zero` — PARTIAL

Enumerated: every census row (`Departure`, a cylinder in its kinds) of the
modules this row names in its finding, its iso-end section and "What is
left" — 53 tests (47 sweep, 3 step-import, 3 editor-core). All 53 pass.
The fillet group's tests are named by module only, so all census rows of its
modules were run (22, `band_turn_overrun_fillet_model` included). Sweep 47 tests 317 s.

| shape / witness | asks | exit |
|---|---|---|
| **circle through the vertex v. plane corner**: `a_ruling_lying_on_a_wall::a_half_rods_rim_across_a_rods_wall_moves_with_its_flat_face` | 5 E, 4 R | (3) cylinder `3v1` `Of(None)` against plane `9v1` `Pair(Point,Point)`, vertex alone, depth 40, `split:unparted`; (1) cylinder `Local` at `sides_are_the_faces` against cylinder `Of(Past)` — **SAME** |
| `edges_lying_in_a_face_part_wherever_they_lie::a_keel_along_a_cylinder_floors_ruling_refuses_only_its_slit` | 16 E, 2 R | cylinder `Of(None)` against plane `Pair(Point,Point)`, vertex alone, depth 40, unparted — **SAME** |
| **two circles through one vertex**: `a_cylinder_through_a_hole_tangent_to_its_wall_{by_pose, beside_other_holes}`, `a_closed_conic_in_the_partners_face::a_boss_over_two_holes_tangent_outside…` | 344 E/24 C/48 R; 88 E/12 C/12 R; 64 E/16 R | cylinder against cylinder, both `Of(None)` or both `Of(Point)`, vertex alone, depth 40, unparted (plus 4 distance-walk `Budget(Depth)`) — **SAME** (3) |
| **lone clip's end beside a seam**: `wedge_through_a_full_turn_collar::every_wedge_…_under_every_boolean` | 275 E, 18 R | cylinder **`Local` at `sides_are_the_faces`** against plane `Pair(Point,Side)`, depth 40 — **SAME** |
| `wedge_through_a_full_turn_collar::a_wedge_across_both_walls_of_a_full_turn_collar_builds` | 9 E | — holds |
| **fillet group** (row's shape: cylinder `Of(None)` against plane `Pair`, unparted): `a_turned_l_plates_run_builds_at_interval` (4 R Interval), `turned_and_moved_rounded_rectangles_chamfer_whole` (8 R Interval), `the_overrun_carves_at_the_certified_scalar` (6 R Interval), `the_interval_overrun_arc_runs_the_f64_way` (2 R Interval) | | the row's shape in each, beside other unparted `Of(Side)`/`Of(Side)` pairs and distance-walk budgets — **SAME** (4) |
| fillet modules, other tests | 10 hold, 8 refuse | `a_compound_corner_of_two_arcs` (plane `Structural` at `beside_curve`'s unread corner v. torus `Of(Side)`), `two_arcs_in_one_run`, the lattice pocket and plate (unparted `Of(Side)`/`Of(Side)` or `Of(Curve(run))`), `a_fillet_turn…`, `the_model_reads…`, `the_sweep_builds…` (`beside_curve`'s last arm, `graph`), `the_needle…` (`present_corner`): none is this row's exit |
| iso-end: `emit_union_seam_rank::crossings_of_an_arc_cut_twice…`, `…of_seams_with_no_start…` | 31 E/22 R; 23 E/30 R | (7 each) both cylinders **`Local` at `sides_are_the_faces`** — **SAME**; the rest plane `Structural` at `beside_curve`'s unread corner or `Of(Curve(past))` against a cylinder `Local` at `sides_are_the_faces` or `Of(None)` |
| the five that held after clip-vertex (`face_face_touch`, `full_turn_wall`, `review_m2_pr5`, `verbs_rim_r1_probes`, `review3_a_meeting_off_the_carrier_says_so`) | all E | — hold |
| the four that lost refusals: `a_boss_inside_a_hole_sharing_a_vertex_beside_the_tip`, `s58_iso_rectangle::merge_coplanar_faces…` | 144 E; 3 E | — now **hold** |
| `short_arcs_at_a_crescents_tip` | 104 E, 24 R | **`departure`'s both-stuck return at depth 0**: plane against plane, both `Structural` at `beside_curve`'s unread-corner arm, 2 vertices near — **MOVED** |
| `axis_lap::an_axis_lap_builds_every_op_as_its_planar_twin_does` | 30 E, 4 R | cylinder `Of(Through)` against plane `Structural` at `beside_curve`'s unread-corner arm, vertex alone, depth 40 — **MOVED** (the wall reads; the plane corner does not) |

| other census tests of the named modules: `a_minted_vertex…::a_wedge_on_the_ruling…` (27 E, holds); `two_wedges_sharing…` (plane `Local` at `present_plane`, depth 10); `a_ruling_lying_on_a_wall::{a_prism_edge…, a_rim_across_a_walls_ellipse…, a_ruling_across_an_ellipse…, two_slanted_bottoms…}` (unparted `Of(None)` v. `Pair(Point,Point)`; both-stuck returns at depths 0, 5, 6, 15; `beside_curve` unread corner); `axis_lap::laps_off_the_rulings…` and `verbs_1031b_arcwind` (cylinder `Local` at `sides_are_the_faces`); `a_kept_rim_leaving…` (cylinder/cylinder `Of(Point)` both, unparted, plus 4 `Crosses`); `an_arc_resting_in_a_cylinder_or_sphere_face…` (cone/sphere, unparted); the 2 other step-import s58 rows hold; `emit_union_seam_rank::crossings_of_one_open_arc…` (plane `Structural` at `beside_curve`'s unread corner v. cylinder `Local` at `sides_are_the_faces` or `Of(None)`) | | not this row's four shapes; listed in `r4.summ` |

Unit rows (`topo --lib`): `presentation_rows::a_wall_and_a_corner_at_a_vertex_mid_line_certify_under_the_lines_plane`
and `a_side_through_a_vertex_is_zero_only_under_a_plane_holding_its_line` pass as pinned.

**Cause.** Each of the four shapes "What is left" names refuses where the
row puts it: a circle's cell beside a shared vertex names no zero
(`Of(None)`, the circle's plane being removed) and no separator parts it
from a plane corner `Pair` or a second circle's cell, at depth 40; the lone
clip's end is `sides_are_the_faces`. The two the row had cut down move:
`short_arcs` now refuses only at `departure`'s both-stuck return (both
planes typed `Structural` at depth 0, a candidate for EMBED's stuck-typing
unit, not for a reading here), and `axis_lap`'s wall is read while the
plane corner is not.
