# EMBEDCHART re-measure: tree STUCK, half-slate a

MEASUREMENT ONLY, never merged. Lane `embedchart-remeasure-stuck-a`.

**Tree.** `origin/embed/stuck-typing` at `e8d3e2cd5f` (EMBED's PR 7974:
`departure`'s both-stuck return replaced by a split unless the two
parts are stuck at a common point, `stuck_together`; verdict-read
merged). Its base is EMBED's landing branch `66370b338c`, **not current
main**; measured as it stands, main not merged in.

**Harness.** This branch is `origin/embedcorner/remeasure-stuck`
(`140111aea`, EMBEDCORNER's port: census door `TMP_GATE`, departure
trace `TMP_TRACE`, `Structural@line` sites), plus one
`MEASUREMENT ONLY:` commit: every `Local` return in `injective.rs`'s
presentations records its line, so the trace prints `Local@<line>` for
any presentation (EMBEDCORNER's port named only two). Sites used below:

- `Local@3262` = `present_chart_in`, `!sides_are_the_faces(...)` (a
  clip's side not covered by its edges, run on);
- `Local@4150` / `Local@4160` = `zero_of`'s two `Local` arms (none seen);
- `Structural(...)@5139` = `beside_curve`'s unread corner
  (`Stuck::Vertices`);
- `R:both-stuck(stuck_together)` = the tree's remaining both-stuck
  return (both parts `Structural`, stuck at a common point, no split);
- `D:Depth` = the pair split to depth 40; the trace prints the last
  split pair's two presentations.

The walk stops a solid at its first refused pair, so a refusing solid
shows one exit. Counts are door asks (a body validated twice is asked
twice). **Profile: dev** (`test`, unoptimized) for every run; timings
are dev wall seconds, one test at a time (`--exact --test-threads 1
--nocapture`), `CARGO_TARGET_DIR` outside the checkout.

The scalars asked are whatever each test builds: the `sweep` rows below
build at `f64` only; the editor-core rows add `Sym<f64>` and `Interval`.

## 1. `coaxial-walls-glued-across-a-circle-read-one-side-with-no-zero` — HOLDS

Enumerated: the row's reproducer, two of the 29 editor-core/viewer
corpus rows the census lists refusing at `1v19`/`3v1` across `20v5`
(the row's 20 plus 9 slow), and the row's two unit pins.

| witness (dev s) | test | asks | exit |
|---|---|---|---|
| `editor-core::all coincidence_door::a_bushing_stacked_on_its_own_axis_glues_its_walls` (26.5) | pass | 4 `f64` + 6 `Sym<f64>`, all `Embedded` (`splits: 0`, every pair `by_kind`) | — |
| `editor-core::all m4_pr8_corpus::every_document_evaluates_green` (89.7) | pass | 584 `f64`, all `Embedded` | — |
| `editor-core::all m10_p_fence::the_corpus_evaluation_at_interval_has_the_f64_outcomes` (~20 min, beside other runs) | pass | 722 `f64` E; 453 `Interval` E, 1 R | the one refusal is not the bushing: a 28-face body, plane `5v1` × cylinder `25v1` both `Of[Side]`, `Budget(Pairs)` 65,536 at depth 36 |
| `topo` `injective::presentation_rows::two_walls_glued_across_a_circle_of_two_arcs_certify_beside_its_joint` | pass | (unit) | — |
| `topo` `injective::presentation_rows::a_face_through_the_unshared_arc_of_a_side_is_not_certified` | pass | (unit) | — |

All 256 `injective::` unit tests pass on this tree (2.9 s).

**Cause.** No exit. The bushing's asks are all `Embedded` with no split
at all: every candidate pair is discharged by kind before a cell is
walked, so neither the missing zero nor the periodic cover is reached.
Not traced which reading discharges it (the cover landed with PR 7322,
which the row's last section already measured passing). The other 27
corpus rows were not run one by one; the whole corpus at `f64`
(`m4_pr8_corpus`) holds, which is the document they share, and at
`Interval` (`m10_p_fence`) only one ask of another body refuses.
`viewer::all` was not built.

## 2. `zero-of-reads-local-where-a-shared-vertex-is-the-corner-of-no-one-clip-pair` — PARTIAL (2 hold, 2 MOVED)

Enumerated: the row's four named tests (the reproducer, the candidate
cylinder/torus instance, the two `embed/iso-end` census tests).

| witness (dev s) | test | asks (f64) | first refused pair, exit |
|---|---|---|---|
| `germ_circle_torus::a_coaxial_seam_on_the_torus_is_placed_by_its_arc` (11.4) | pass | 4 E, 3 R | torus `3v1` × torus `4v3`/`7v3`/`5v5` across `16v1`/`17v1`/`18v1`, `Depth` 40: one torus `Of[Side]`, the other `Local@3262` (`sides_are_the_faces`), the cell at `u ∈ (π/4, π/4+7.7e-4)`, vertex `7v1`/`8v1` in reach |
| `germ_plane_torus_chord::tangs_tube_on_a_latitude_builds_its_true_body` (20.4) | pass | 19 E | — |
| `a_minted_vertex_on_a_curved_face::a_wedge_on_the_ruling_answers_every_op_in_both_slots` (3.7) | pass | 26 E | — |
| `parallel_cylinder_join::a_seam_lying_on_the_other_wall_joins_along_the_carried_ruling` (11.8) | pass | 21 E, 6 R | 4: cylinder `3v1` `Of[Past(XHi)]` × cylinder `4v1` `Local@3262`, vertex `12v1`, `Depth` 40; 2: plane `2v1` `Structural@5139` (unread corner, `9v1`) × cylinder `4v3` `Local@3262`, `Depth` 40 |

**Cause.** The row's exit (`zero_of` refusing `Local`) describes none of
the refusals: no `zero_of` `Local` site appears in any trace. Where the
two tests still refuse, the curved cell is refused one step earlier, at
`present_chart_in`'s cover check (`sides_are_the_faces`: a clip's
edges, run on, do not cover the cell's side), in a cell that starts on
the face's own chart line (`u = π/4` for the torus, `u = π` for the
cylinder) beside the shared vertex. The candidate instance (`tangs_tube`)
and the minted wedge now hold.

## 3. `vacuous-reads-a-cell-at-a-corner-local-at-every-depth` — PARTIAL (rim bucket: 12 hold, 1 unmeasured to its end; corner shape: 3 SAME, 1 MOVED)

Enumerated from `census-c2a0c41f40.json` (`embed/gate-measure`) as the
row's last two measurement sections scoped it: the 13 `2-refused`
`Cylinder/Torus` edge tests, the one `Torus/Cylinder` row, and the 11
`Plane/Torus` + `Torus/Plane` Boolean rows (4 corner shape, 7 the row
calls not its own). All `f64` unless noted.

**The rim bucket (two collinear edges), 13 + 1.**

| witness (dev s) | test | asks | exit |
|---|---|---|---|
| `blend_bore_two_rims` ×3 (32, 17, 123) | pass | 22, 14, 54 E | — |
| `blend_value_decided_rows::a_disc_rim_records_its_joints_and_its_supports` (2.2) | pass | 2 E | — |
| `closed_chain_junctions` ×3 (34, 14, 15) | pass | 38, 19, 23 E | — |
| `review_closed_chain_junctions_r1_probes` ×2, `_r2_probes` ×1 (8, 49, 25) | pass | 4, 51, 25 E | — |
| `rim_of_structural_review_probes::every_circle_edge_of_the_public_door_corpus_answers_against_the_oracle` (53) | pass | 151 E | — |
| `germ_plane_torus_chord::tangs_tube_on_a_latitude_builds_its_true_body` (20) | pass | 19 E | — |
| `step-import::all tier_gate::every_corpus_import_passes_the_shared_gate` (dev) | **FAIL** (below) | 43 E, 5 R before the panic | no rim: 4 `both-stuck(stuck_together)` (plane×plane at `3v1`, `6v1`; nurbs×plane at `12v1`, `5v1`), 1 plane `Of[Side]` × plane `Of[Side]` `Depth` 40 |
| `editor-core::all coincidence_door::the_coaxial_stage6_unions_are_green_at_f64_on_their_coaxial_rows` (58) | pass | 45 f64 + 14 `Sym<f64>` + 16 `Interval`, all E | — |

`tier_gate` fails on this tree in dev at `tests/tier_gate.rs:1236`:
`halfcap_eps6.step` refuses with the recorded message but a margin
printed `9.99999999978924e-9` against the table's
`9.999999999789241e-9` (one digit of a float's rendering). Not the
gate's doing (it never acts); the corpus bodies after `halfcap` were not
asked. Not checked whether release reads the same.

**The corner shape, 4.**

| witness (dev s) | test | asks | first refused pair, exit |
|---|---|---|---|
| `contact11_torus_chart_l::a_notched_half_donut_answers_its_volume` (6.8) | pass | 1 E, 1 R | **MOVED**: torus `4v1` × plane `7v5` across `18v1`, `Depth` 40, torus cell `u ∈ (π/2−7.7e-4, π/2)`, `v ∈ (−3.1e-3, 0)` presented `Of[None]` (the L's reflex corner), plane `Of[Curve]`; both presented, not parted |
| `germ_plane_torus_chord::a_bar_on_the_donuts_meridian_plane_builds_its_true_body` (68) | pass | 10 E, 9 R | SAME: plane `Of[Curve]` × torus `Local@3262` (`sides_are_the_faces`), `Depth` 40; torus cell `u ∈ (0, 1.5e-3)`, `v ∈ (2.72435, 2.73049)` across the edge's end `2.7300758` |
| `…::a_box_edge_piercing_a_one_face_torus_builds_its_true_body` (129) | pass | 32 E, 27 R | SAME: plane `Of[Curve]` × torus `Local@3262`, `Depth` 40, torus cell at `u = π/2` |
| `…::a_one_face_torus_whose_vertex_lies_on_the_box_face_builds_its_true_body` (35) | pass | 10 E, 9 R | SAME: as above |

**The 7 the row names not its own** (`curved-presentation-…`): every
traced refusal is `departure`'s both-stuck return on this tree
(`both-stuck(stuck_together)`, both faces `Structural` at
`beside_curve`'s unread corner, `@5139`, at a common vertex, no split):
`germ_plane_torus_frame::a_nearest_tie…` 6 E 3 R;
`germ_plane_torus_spiric::the_donuts_spiric_poses…` 66 E 42 R;
`…::the_fat_corner_bars_lens_is_the_true_body` 24 E 240 R;
`germ_torus_doors::a_chord_across_the_hole…` 1 E 1 R;
`mesh::all reach_probes::a_ring_stored_a_period_away…` 75 E 21 R;
`…::a_torus_wall_holding_a_spiric_ring…` 18 E 12 R.
`mesh::all lift_probes::a_ring_sits_in_its_outer_loops_polygon…`
**timed out at 500 s** (dev) after 51 asks: 42 E, 3 both-stuck, 6 plane
× cylinder `Depth` 40 (both `Of[Curve]`, or one `Structural@5139`).

**Cause.** The rim bucket no longer refuses: its 12 runnable tests
certify every solid, as the joint reading (PR 7322) measured on its
branch. The corner shape does: in three of the four the torus cell past
an edge's end is still refused at `present_chart_in`'s cover check
(`sides_are_the_faces`), which is the row's exit (`vacuous` not asked,
`inside` set by a line whose edge stops short). `contact11`'s first
refusal is now elsewhere: its notch cell is not the first refused, and
the first is the L's reflex corner, presented on both sides and parted
by no separator. Whether its notch cell still reads `Local` is not
shown (the walk stops at the first refusal).

## 4. `a-shared-vertex-the-chart-holds-on-one-clip-only-reads-no-zero` — PARTIAL (core 13: 1 holds, 10 SAME, 2 MOVED; extras 4: 1 holds, 3 MOVED)

Enumerated: the census tests the row's "What is left" names per shape,
taken from `census-c2a0c41f40.json`; the fillet group by its three
modules' `Cylinder/Plane` rows plus the named `a_turned_l_plates_run`
(**not exact**: the row does not list which `band_*` tests form the
group); the two `emit_union_seam_rank` rows of its iso-end section; and,
as extras, the four tests its clip-vertex section says kept some
refusals. The unit pin
`a_wall_and_a_corner_at_a_vertex_mid_line_certify_under_the_lines_plane`
passes (with the 256 `injective::` rows).

| shape / witness (dev s) | test | asks | first refused pair(s), exit | status |
|---|---|---|---|---|
| circle through vertex vs plane corner: `a_ruling_lying_on_a_wall::a_half_rods_rim_across_a_rods_wall_moves_with_its_flat_face` (5.2) | pass | 4 E, 4 R | 3: cylinder `Of[None]` × plane `Of[Point]`, vertex, `Depth` 40; 1: cylinder `1v3` `Local@3262` × cylinder `3v1` `Of[Past]` | SAME |
| `edges_lying_in_a_face_part_wherever_they_lie::a_keel_along_a_cylinder_floors_ruling_refuses_only_its_slit` (13) | pass | 15 E, 2 R | cylinder `Of[None]` × plane `Of[Point]`, `Depth` 40 | SAME |
| two circles: `a_cylinder_through_a_hole_tangent_to_its_wall::…_beside_other_holes` (21) | pass | 87 E, 12 R, 12 `Crosses` | cylinder × cylinder at a vertex, both `Of[None]` or both `Of[Point]`, `Depth` 40 | SAME |
| `…::…_by_pose` (65) | pass | 343 E, 44 R, 4 `Budget`, 24 `Crosses` | as above | SAME |
| `a_closed_conic_in_the_partners_face::a_boss_over_two_holes_tangent_outside_with_no_vertex_at_either_touch` (25) | pass | 63 E, 16 R | cylinder `Of[None]` × cylinder `Of[None]`, vertex, `Depth` 40 | SAME |
| lone clip's end by a seam: `wedge_through_a_full_turn_collar::a_wedge_across_both_walls_of_a_full_turn_collar_builds` (2.5) | pass | 8 E | — | HOLDS |
| `wedge_through_a_full_turn_collar::every_wedge_through_a_full_turn_collar_builds_under_every_boolean` (107) | pass | 274 E, 18 R | cylinder `Local@3262` (`sides_are_the_faces`) × plane `Of[Point]` or `Of[Side]`, `Depth` 40 | SAME |
| fillet: `band_open_mixed_chain_shapes::a_turned_l_plates_run_builds_at_interval` (7.8) | pass | 4 R (`Interval`) | cylinder `Of[None]` × cylinder `Of[Point]` (`Budget`), plane `Of[Point]` × cylinder `Of[None]` | SAME |
| `band_closed_mixed_chain_shapes::turned_and_moved_rounded_rectangles_chamfer_whole` (165) | pass | 19 E f64; 8 E, 8 R `Interval` | cylinder `Of[None]` × plane `Of[Side]`, `Depth` 40 (6; 2 `Budget`) | SAME |
| `band_turn_overrun_fillet::the_needle_builds_then_refuses_at_the_turn_as_it_flattens` (125) | pass | 44 E, 6 R | 4: cylinder `Local@5148` (`beside_curve`'s last arm) × plane `Of[Side]`; 2: cylinder `Of[Side]` × plane `Local@7313` (`graph`) | MOVED |
| `band_turn_overrun_fillet::the_sweep_builds_every_convex_overrun_at_the_probes_closed_forms` (1,399) | pass | 1,079 E, 54 R | `Local@5148` × `Of[Side]` 22; `Local@7313` (`graph`) × `Of[Curve]` 18 or alone 4; `Local@6669` (`present_line_corner`, `only`) × `Of[Side]` 8; both presented 4 | MOVED |
| seam ruling halves: `editor-core::all emit_union_seam_rank::crossings_of_an_arc_cut_twice…` (61) | pass | 30 E, 22 R | 7: cylinder `7v3` × cylinder `8v3`, both `Local@3262`; others plane `Structural@5139` × cylinder `Local@3262` or `Of[None]` | SAME |
| `…::crossings_of_seams_with_no_start…` (70) | pass | 22 E, 30 R | 7 the same two halves, both `Local@3262`; others cylinder `Local@3262` × plane `Of[Curve]` | SAME |
| extra: `a_closed_conic_in_the_partners_face::short_arcs_at_a_crescents_tip` | **timed out 300 s** | 5 E, 10 R to then | `Budget(Pairs)` 65,536: plane `Local@4707` (`present_plane`, two edges sharing no vertex) × cylinder `Of[Side]`; 4 both-stuck (plane×plane) | MOVED |
| extra: `…::a_boss_inside_a_hole_sharing_a_vertex_beside_the_tip` | **timed out 300 s** | 0 E, 6 R to then | `Budget(Pairs)`: as above | MOVED |
| extra: `axis_lap::an_axis_lap_builds_every_op_as_its_planar_twin_does` (5.4) | pass | 29 E, 4 R | cylinder `Of[Through]` × plane `Structural@5139` (unread corner), `Depth` 40 | MOVED |
| extra: `step-import s58_iso_rectangle::merge_coplanar_faces…` (2.1) | pass | 2 E | — | HOLDS |

`Crosses` asks are not refusals; not traced (the clip-vertex section's
55-test table already counted 64 `Crosses`, unchanged).

**Cause.** The row's four shapes still describe most exits. The circle
through a vertex against a plane corner and the two tangent circles
refuse where the row's after-review section left them: the wall (or
both walls) presented with no zero (`Of[None]`) or the corner point,
and no separator parts the pair at depth 40. The seam shapes refuse at
`sides_are_the_faces`, as the row says. In the fillet group the two
`band_turn_overrun_fillet` tests now refuse at `beside_curve`'s last arm
(EMBEDCORNER's `a-cell-holding-two-converging-walls-…`), `graph` and
`present_line_corner`, not at a lone clip's end. No `zero_of` `Local`
site appears in any trace on this half-slate.
