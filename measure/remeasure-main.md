# EMBEDCORNER re-measure on MAIN

Tree: `origin/main` at `cff2be1fe6`, plus this branch's `MEASUREMENT ONLY:`
commits (the harness). Never merged.

## Summary

| # | row | status | counts |
|---|---|---|---|
| 1 | `a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving` | PARTIAL | 42 tests: 32 hold, 10 MOVED (8 only at `Interval`; 1 is row 4's) |
| 2 | `a-cell-holding-two-converging-walls-is-left-to-a-smaller-cell-that-never-comes` | SAME | 12 tests: 10 SAME, 2 MOVED |
| 3 | `a-vertex-alone-quadrant-a-cell-holds-along-one-edge-has-no-width-to-depart-across` | HOLDS | 4 of 4 |
| 4 | `a-corner-of-two-curves-is-read-as-no-run` | SAME | 2 census tests refuse as the row says; unit rows pin unread |
| 5 | `a-lunes-cavity-refuses-its-shell-at-interval` | SAME | exit is `departure`'s both-stuck return, depth 5 |
| 6 | `a-cell-whose-side-lies-a-rounding-off-a-curved-edge-reads-local-at-every-depth` | MOVED | the distance split's `Budget(Depth)`, no departure asked |
| 7 | `a-plane-cell-holding-an-arc-and-a-line-across-a-thin-face-reads-local` | PARTIAL | 11 tests: 10 hold, 1 MOVED |
| 8 | `two-plane-faces-on-one-line-through-a-vertex-they-share-alone-refuse-at-interval` | HOLDS | 2 of 2 |
| 9 | `the-line-edges-plane-bisects-by-headings-read-off-the-rectangles-middle` | MOVED | no same-side plane in 2,840 asks |

## How the question was asked

- **The door.** `tmp_gate` (`crates/topo/src/clearance.rs`), ported from
  `origin/embed/both-stuck-probe` `d06731f949`: under `TMP_GATE`, every
  solid of every body finished at rest is asked `clearance::embedded`
  (strict bound, depth 40, 65,536 pairs) at its own scalar, and the
  verdict printed (`TMPGATE`), never acted on. Adapted: hooked at **both**
  at-rest doors (`AtRestBody::validate` and `validate_assembled`; the
  probe hooked the first only), and each line names its test (the libtest
  thread name).
- **The exit.** Each refusal the walk raises prints `TMPREFUSE` with its
  site in the walk (`refuse`: an `Outcome::Refuse`; `budget`: a split
  past the depth or pair budget), the pair's depth, and the last
  `departure` call's note: which return it took (`BOTH-STUCK`: the
  both-stuck return; `split:unpresented`: a face unpresented;
  `split:unparted`: both presented, no separator parted them), each
  face's presentation (`Of(<zero>)`, `Pair(..)`, or `Structural@<line>` /
  `Local@<line>`, the line of the last such value built), and the cell.
  The site-by-line is the probe's `st(line!())` (`3eba5ca7ca`), applied
  to every `Structural` and `Local` built in `injective.rs`'s production
  code; lines are resolved to their function here. Rows 1–4 and 7–8 were
  run before the next bullet's prints existed: there a `Budget(Depth)`
  with no `TMPREFUSE` line is the walk's distance split past depth (a
  pair near no shared cell).
- Added for rows 5, 6, 9 (a second and third harness commit): the
  distance split's budget refusal printed (`site=distance`, with both
  cells); `TMP_READON`, which lets the injectivity walk read on past a
  refusal as the clearance walk does (row 9 only); a count of `continues`
  asks that found two rims not `one_conic`, per `departure` call (row 5);
  `TMP_BIS`, every plane `planes_through` offers at an unparted split,
  signed on both faces by `sign_on` (row 9).
- Release builds (`CARGO_TARGET_DIR` this lane's own): the `all` test
  binaries of `sweep`, `editor-core`, `topo` 31.5 min cold; `topo --lib`
  and `mesh` 9.5 + 5.3 min; each `sweep` rebuild after a `topo` print
  12.3 min. Runs `--exact --nocapture --test-threads=8`, release; row 1's
  39 sweep tests 103 s, row 2's 11 220 s, the rest under 20 s each. Each
  finished body is asked as often as the op finishes it, so counts are of
  asks, not of distinct bodies (most bodies are asked twice).

## 1. `a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving` — PARTIAL (32 hold, 10 MOVED)

Enumerated as the row's last measurement scoped it: the 42 census rows of
`measure/gate/census-c2a0c41f40.json` (`origin/embed/gate-measure`) in the
row's nine modules with kinds `Plane/Cylinder` or `Cylinder/Plane` and shape
`Uncertified/Departure/Edge` (36 + 5 + 1, which is the row's 42). Every test
passes; the column is the gate's verdict.

| witness | gate asks | exit (pair, depth, departure's return, presentations) |
|---|---|---|
| 30 sweep + 2 editor-core tests (`remeasure-main/row1-*.summ`) | all `Embedded`, both scalars | — |
| `editor-core band_closed_mixed_chain_names::every_edge_of_a_rounded_pocket_fillets_at_its_closed_form` | f64: 9 E, 2 R | `Uncertified{Departure}` plane `1v1` × cylinder `44v1`, edge `89v1`, depth 40, `split:unparted`, plane `Of(Curve(run))`, cylinder `Of(Side)`, near 1 edge + 1 vertex |
| `band_closed_mixed_chain::a_rounded_plate_filleted_all_round_removes_pappuss_volume_at_interval` | Interval: 4 E, 4 R | (2) `Budget(Pairs)` plane `5v1` × cyl `29v1` at depth 37, unparted, plane `Of(Side)` / cyl `Of(Side)`, edge only; (2) `Uncertified{Departure}` plane × cyl, depth 40, unparted, plane `Of(Curve(run))` / cyl `Of(Side)`, at a vertex |
| `band_closed_mixed_chain_shapes::a_lattice_drawn_pockets_mouth_off_the_origin_fillets_whole` | f64 16 E; Interval 12 E, 2 R | `Uncertified{Departure}` plane × cyl, depth 40, unparted, `Of(Side)` / `Of(Side)`, edge only |
| `band_closed_mixed_chain_shapes::a_lattice_drawn_rounded_plate_fillets_whole` | f64 10 E; Interval 4 E, 4 R | unparted at depth 40: `Of(Side)`/`Of(Side)` on an edge (2); `Of(Curve(run))`/`Of(Side)` at a vertex (2) |
| `band_closed_mixed_chain_shapes::turned_and_moved_rounded_rectangles_chamfer_whole` | f64 20 E; Interval 8 E, 8 R | (6) cyl `3v1` `Of(None)` × plane `10v1` `Pair(Side,Point)`, depth 40, unparted, at a vertex; (2) `Budget(Depth)` of the distance walk |
| `band_mixed_rim_shared_supports::an_outline_through_a_disc_of_a_few_arcs_fillets_at_pappus` | f64 10 E; Interval 4 E, 4 R | `Budget(Pairs)` at depth 37, unparted, `Of(Side)`/`Of(Side)`, edge only |
| `band_open_mixed_chain::an_l_plates_rounded_corner_run_fillets_whole_at_interval` | Interval 6 E, 2 R | plane `Pair(Point,Side)` × cyl `Of(Side)`, depth 40, unparted, at a vertex |
| `band_open_mixed_chain_shapes::a_turned_l_plates_run_builds_at_interval` | Interval 4 R | (2) plane `Pair(Point,Side)` × cyl `Of(None)`, depth 40, unparted, at a vertex; (2) `Budget(Depth)` of the distance walk |
| `band_open_mixed_chain_shapes::two_arcs_in_one_run_build` | f64 30 E; Interval 2 E, 2 R | `Budget(Pairs)` depth 38, unparted, `Of(Side)`/`Of(Side)`, edge only |
| `band_open_mixed_chain_shapes::a_compound_corner_of_two_arcs_builds` | f64 14 E, 12 R | plane `1v1` × **torus** `16v1`, edge `32v1`, depth 40, `split:unpresented`: plane `Structural` at `beside_curve`'s unread-corner arm, torus `Of(Side)` — row 4's cause, not this row's |

**Cause.** The row's cause — `leaves_line` spending its halvings at the
tangent vertex and refusing `Local` — describes no exit on main: no refusing
cell has a face `Local` at `leaves_line`, and no refusal is `departure`'s
both-stuck return. At `f64` every witness but two certifies. The ten that
refuse exit with both faces presented and no separator parting them
(`departure`'s piece-pair loop, `planes_through` / `graph_of` under
`sign_on`): at the vertex with the plane read as the run through it
(`Of(Curve(run))`) or as two corner pieces (`Pair`), or along the line edge
alone with both faces `Of(Side)`; eight of the ten only at `Interval`. The
compound corner is row 4's.

## 2. `a-cell-holding-two-converging-walls-is-left-to-a-smaller-cell-that-never-comes` — SAME (10 of 12), 2 MOVED

Enumerated: the row's seven traced tests and its fourth untraced one by
name; `reach_split_gate_window`, `split_section_rings` and `winding_rows`
by the census rows of those modules in the cylinder buckets (one, two and
one test: the row counts 11, so one of `split_section_rings`'s two may not
be its own; both measured). All pass; every one refuses at the gate. Line
4864 is `beside_curve`'s last arm (`None => Unpresented::Local`), 4855 its
unread-corner arm. All at `f64` (no witness asks at `Interval`).

| witness | gate asks | exits |
|---|---|---|
| `tang_circle_cylinder::parallel_cylinders_that_pierce_build_at_the_closed_form` | 56 E, 30 R | 14 of 15 distinct refusals elsewhere: cylinder `Local` at `present_chart_in` against plane `Structural` at `beside_curve`'s unread-corner arm or `Of(Curve(past))`; plane `Local` at `graph`; one plane `Local@beside_curve`'s last arm. All depth 40, `split:unpresented` — **MOVED** |
| `band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end_builds_in_every_op` | 13 E, 4 R | plane `7v5` × cyl `10v1`, both `Local` at the last arm, 2 near edges, depth 40 |
| `split_across_a_revolve_seam::a_plane_touching_a_bore_rim_splits_alike_under_either_normal` | 17 E, 64 R | last arm on the cylinder (against plane last arm or `through_of`), depth 40; also **both-stuck returns at depth 0** (both `Structural` at the unread-corner arm, 2 near edges, 2–3 vertices) and cyl `Local` at `sharing` against plane `Of(Point)` at a vertex alone |
| `bisector_lane_stubs::a_wall_stored_far_off_its_faces_builds_at_the_closed_form` | 22 E, 8 R | cyl `8v3` `Local` at the last arm, partner cyl `Of(Side)`, depth 40 |
| `band_turn_overrun_fillet::the_sweep_builds_every_convex_overrun_at_the_probes_closed_forms` | 1084 E, 50 R | last arm on the cylinder vs plane `Of(Side)` (4 asks); `graph` `Local` on both (2); unparted `Of(Side)`/`Of(Curve(run))` (1); the rest the distance walk's `Budget(Depth)` |
| `band_turn_overrun_fillet::a_fillet_turn_builds_at_the_chamfers_band_and_escalates_in_its_own` | 10 E, 2 R | plane `Pair(Point,Side)` × cyl `Local` at the last arm, depth 40 |
| `band_turn_overrun_fillet_model::the_model_reads_the_box_corner_by_hand_and_every_witness` | 67 E, 4 R | plane `Local` at the last arm × cyl `Of(Side)`, depth 40 |
| `split_across_a_revolve_seam::a_plane_touching_a_bore_rim_at_its_seam_splits_alike_under_either_normal` | 3 E, 8 R | both `Local` at the last arm (edge + 2 vertices), depth 40; cyl `Local` at `sharing` vs plane `Of(Point)` at a vertex alone |
| `reach_split_gate_window::a_cut_clear_of_the_faces_window_splits` | 637 E, 53 R | last arm on plane and/or cylinder against each other or a torus `Of(Side)`, depth 40; **both-stuck returns at depth 0** (both at the unread-corner arm); the distance walk's `Budget(Depth)` |
| `split_section_rings::a_plane_through_a_seam_corner_is_one_section_face_per_half` | 24 E, 4 R | both `Local` at the last arm, depth 40 |
| `split_section_rings::a_split_across_a_ringed_wall_mints_each_segment_on_one_curve` | 5 E, 4 R | only the **both-stuck return at depth 0**: cyl × plane both `Structural` at `beside_curve`'s unread-corner arm, 2 near edges, 3 vertices — **MOVED** |
| `mesh winding_rows::a_band_narrower_than_its_clearance_meshes_within_its_certificate` | 14 E, 3 R | plane `Of(Curve(past))` × cyl `Local` at the last arm, depth 40 |

**Cause.** `beside_curve`'s last arm is still where ten of the twelve
refuse, at depth 40 with no split helping, so the row's cause stands as
the exit; whether each refusing cell holds two converging walls was not
re-printed. Two of them (the bore rim, the window cut) also refuse on
other solids at `departure`'s **both-stuck return** at depth 0, both
faces `Structural` at `beside_curve`'s unread-corner arm, and the ringed
wall refuses there alone: candidates for EMBED's stuck-typing unit
rather than this row. The tangent-circle cylinders
now refuse mostly at `present_chart_in` and the unread-corner arm.

## 3. `a-vertex-alone-quadrant-a-cell-holds-along-one-edge-has-no-width-to-depart-across` — HOLDS

The row's four tests, by name. All pass; every solid they finish
certifies at `f64` (none asks at `Interval`).

| witness | gate asks |
|---|---|
| `topo split_through_an_apex::a_split_through_an_apex_closes_each_corner_of_its_section_on_its_own` | 260 E |
| `sweep join_pierce_runs_sweep::a_shared_vertex_fan_reads_its_cuts_from_its_own_first_entry` | 70 E |
| `sweep join_rc_probes::reflex_corner_edge_in_face_poses_build_every_op_undeclared` | 220 E |
| `sweep band_mixed_vertex::the_odd_edge_with_one_other_chamfers_at_the_flush_fixture` | 9 E |

**Cause.** No longer an exit on main: the four pairs the row traced
(`Zero::Point` on both, a rectangle of no width across the vertex's edge)
no longer refuse. Not traced which landed unit reads them (the row names
`embed/remeter`'s metering at the faces' reach as the pin).

## 4. `a-corner-of-two-curves-is-read-as-no-run` — SAME

The row's two census tests, its acceptance's suite row and its three
`injective` unit rows. All pass.

| witness | result |
|---|---|
| `band_closed_mixed_chain_shapes::a_four_arc_barrel_fillets_whole` | f64 3 E, 2 R; Interval 2 E, 2 R: plane `1v1` × torus `15v1` across edge `29v1`, depth 40, `split:unpresented`, plane `Structural` at `beside_curve`'s unread-corner arm, torus `Of(Side)`, at the vertex — both scalars |
| `band_open_mixed_chain_shapes::a_compound_corner_of_two_arcs_builds` | f64 14 E, 12 R: plane `1v1` × torus `16v1` across edge `32v1`, depth 40, the same exit |
| `self_intersection_proves_injectivity::a_support_face_c1_through_a_vertex_is_embedded_at_its_tangent_joints` | f64 19 E (the barrel is not yet a body row there) |
| `self_intersection_proves_injectivity::a_support_face_c1_through_a_vertex_at_interval` | Interval 6 E, 1 R: the whole rounded plate, pinned refused, plane × cylinder `Of(Side)`/`Of(Side)` unparted along an edge, `Budget(Pairs)` at depth 37 (row 1's Interval class, not this row's) |
| `injective::presentation_rows::{a_curved_next_edge_that_comes_back_into_r, two_arcs_of_one_circle_are_read_on_through_their_vertex, an_arc_of_one_circle_that_does_not_continue_the_shared_arc_is_not_read}` | pass: still pinning unread / `Structural` |

**Cause.** As the row says: the corner of two curved edges has no
reading, so `beside_curve` types the plane `Structural` (its unread-corner
arm) in every cell holding the vertex. Not the both-stuck return: the
torus is presented, so the pair splits to depth 40 and ends
`Uncertified { Departure }`. The barrel refuses at `Interval` as well as
at `f64`.

## 5. `a-lunes-cavity-refuses-its-shell-at-interval` — SAME, at `departure`'s both-stuck return

| witness | result |
|---|---|
| `self_intersection_proves_injectivity::a_two_arc_lunes_hollow_is_refused_by_its_shell_at_interval` | pass (the shell still refuses `CavityUncertified { Uncertified { Departure } }` at `Interval`) |
| `…::a_two_arc_lune_holds_at_both_scalars` | pass; door 3 E |

The refused cell: plane cap `1v1` × sphere `3v1` across edge `3v1`, one
vertex near, at **depth 5**, `Uncertified { Departure }` raised by
**`departure`'s both-stuck return** (both parts `Structural`, no split):
the plane `Structural` at `beside_curve`'s unread-corner arm, with two
`continues` asks in that cell finding the two rims not `one_conic`; the
sphere `Structural` at `present_posed`'s unread corner
(`set.unread_corner`).

**Cause.** The row's trace holds as far as it went: the cap's corner is
unread in that cell, and `one_conic` is what `continues` fails on there
(counted, not traced per rim). What the row did not say is how it exits:
both parts stuck, refused before any split — EMBED's both-stuck return,
which its log of 2026-12-01 reports this hollow stops refusing at when
the return is replaced by a split.

## 6. `a-cell-whose-side-lies-a-rounding-off-a-curved-edge-reads-local-at-every-depth` — MOVED

| witness | result |
|---|---|
| `self_intersection_proves_injectivity::a_drum_of_radius_0_7_runs_out_of_depth_off_its_half_circle` | pass (still `Budget`, `refused > 0`) |

The refusal: disc `1v3` × half-annulus `2v1`, **`Budget(Depth)` at depth 40
from the walk's distance split** (`Bound::pair` in `clearance.rs`, past its
touching branch), not from `departure`: cells `u ∈ (−0.35, −0.3493)` on the
disc and `u ∈ (−0.35068, −0.35000000000000003)` on the half-annulus, either
side of the half-circle `u = −0.35`. `departure` is not asked of the
refusing pair: no shared cell is near in the two cells' locals (`Near::of`
empty), and the distance test cannot part two faces that touch there.
Whether its ancestors were asked `departure` was not printed.

**Cause.** The geometry is the row's (the half-annulus's cell side lies a
rounding off the half-circle it does not hold), but the exit is not: on
main the refusing pair reaches no presentation, so its exit is not
`graph_read`'s `Local` at step 1. Inferred from the printed cells, not traced: the
half-annulus cell's local boundary lacks `6v3`, so the pair is not near.

## 7. `a-plane-cell-holding-an-arc-and-a-line-across-a-thin-face-reads-local` — PARTIAL (10 hold, 1 MOVED)

Enumerated from the census: the row's two
`a_short_shallow_strut_between_wide_walls_is_a_corner` tests, the two
`review_must_carry_rule_r*_probes`, and every `wedge_end_doors` test in the
plane/plane `Uncertified/Departure/Edge` bucket — seven, where the row
counts "5, and `a_cut_across_a_tangent_seam_…`" (six), so one is likely
not the row's; all measured (11). All pass; `f64` only.

| witness | gate asks | exit |
|---|---|---|
| both `a_short_shallow_strut_…` tests, both `review_must_carry_rule_r*` probes, and `wedge_end_doors::{a_cut_across_a_tangent_seam_…, a_cut_turned_about_the_ruling_…, a_split_tangent_to_a_thin_shoulder_…, a_thin_shoulders_seam_is_clean_…, an_offset_cap_re_asks_…, the_shoulder_seam_stores_one_description_…}` | all E (1–75 each) | — |
| `wedge_end_doors::a_plane_tangent_to_a_hole_answers_every_op` | 5 E, 1 R | plane `2v3` × **cylinder** `7v1` at a **vertex alone** (`5v1`), depth 40, `split:unparted`, both `Of(Point)`: a cell of width 1.3e-3 × 3.3e-4 on the plane, the plane's corner and the cylinder's corner at the vertex, no plane through the vertex parting them — **MOVED** |

**Cause.** `curved_walls`' thin-face `Local` is not an exit on main for
any of the eleven. The one refusal is a plane against a cylinder at a
vertex they share alone, both presented as their corner point and not
parted (`departure`'s vertex-alone plane, `planes_through`), the census's
plane/plane pair having moved on. Band and price: nothing left of this
row's cause to price on these witnesses.

## 8. `two-plane-faces-on-one-line-through-a-vertex-they-share-alone-refuse-at-interval` — HOLDS

| witness | result |
|---|---|
| `self_intersection_proves_injectivity::a_wall_holds_against_a_face_at_a_vertex_mid_ruling` (slow set: both builds, as built / turned / a hundred out, `f64` and `Interval`, whole body at the door) | pass; door asks 28 E at `f64`, 22 E at `Interval` |
| `…::a_wall_holds_against_a_face_at_a_vertex_mid_ruling_as_built` | pass; 4 E |

**Cause.** Gone on main: the test now asserts `holds_at_both` for the
whole body in every pose (it pinned the `Interval` refusal when the row
was filed), and it passes. The row's second body (the block reaching to
`x = 2`) is no test and was not built.

## 9. `the-line-edges-plane-bisects-by-headings-read-off-the-rectangles-middle` — MOVED

| witness | result |
|---|---|
| `sweep parallel_cylinder_join::seams_lying_on_the_walls_read_the_axes_across_the_region` | pass; door 147 E, 42 R (`f64`) |

**At the door** (the walk ends at its first refusal): every refusal is a
face unpresented — cylinder `Local` at `present_chart_in` or `Of(Through)`
against plane `Structural` at `beside_curve`'s unread-corner arm, depth 40
— or **`departure`'s both-stuck return at depth 0** (plane and cylinder
both `Structural` at the unread-corner arm). None is an unparted pair.

**Read on past the first refusal** (`TMP_READON`, harness switch: the
injectivity walk reads on as the clearance walk does): 1,030 refusals;
`split:unparted` at a line edge between two cylinders in 28 of them (faces
`1v3` × `5v3`, `1v3` × `3v1`), the `1v3` rectangle `Of(None)` with a width
of `7.8e-11`–`2.3e-10` across `u = π`: this row's thin rectangle. Under
`TMP_BIS` every plane `planes_through` offers at every unparted split of
the test was signed on both faces (2,840 asks): **none** reads both faces
definite and on one side (the row's signature, `+0.707 / +0.707`). 476 read the thin face `None` and its partner
definite (`None / Some(Negative)` under a plane `n ≈ (0.02, 1, 0)` through
the ruling), 1,406 read both `None`.

**Cause.** The row's exit — the other bisecting plane taken, both faces
signed on one side of it — does not occur on main in its one test. The
thin rectangle is still there, but the plane through the edge now leaves
the thin face undecided within the band (the margin over a width of
rounding), which is `a-vertex-alone-quadrant…`'s shape on a line edge, not a
wrong bisector. The door's verdict on these solids is decided earlier, at
unpresented faces and the both-stuck return.
