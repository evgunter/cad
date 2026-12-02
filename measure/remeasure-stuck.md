# EMBEDCORNER re-measure: tree STUCK

MEASUREMENT ONLY, never merged. Lane `embedcorner-remeasure-stuck`.

**Tree.** `origin/embed/stuck-typing` at `e8d3e2cd5f` (EMBED's unit that
replaces `departure`'s both-stuck return with a split unless the two
parts are stuck at a common point, `stuck_together`; verdict-read
merged; base EMBED's landing branch `66370b338c`, **not current main**).
Measured as it stands; main was not merged into it.

**Harness** (`MEASUREMENT ONLY:` commits on this branch, ported from
`origin/embed/both-stuck-probe` `d06731f949`/`3eba5ca7ca` and adapted):

- the census door `clearance::tmp_gate`, asked from
  `AtRestBody::validate` under `TMP_GATE` of every solid of every body
  finished, with the verdict's own facts (`embedded` takes a
  `Geometric` on this tree), budgets depth 40 / 65,536 pairs, printed
  as `TMPGATE <scalar> ... verdict=...`, never acted on;
- `departure` wrapped (`TMP_TRACE`): every refusal printed with both
  faces' presentations (`[R]`), tagging the `stuck_together` return
  `both-stuck(stuck_together)`; a depth- or pair-floor refusal in the
  walk prints the last split's pair (`[D]`). Each `Structural` carries
  its site (`@line`), each `Local` from `beside_curve`'s last arm or
  `unread`'s far edge likewise (`Local@line`, second build only; `Local@0`
  is an uninstrumented `Local`). Sites: `@5139` = `beside_curve`'s unread
  corner (`Stuck::Vertices`); `Local@5148` = `beside_curve`'s last arm
  (`None => Local`); `Local@2076` = `unread` (far edge). At most six trace
  rows per solid.
- The walk stops a solid at its first refused pair, so each refusing
  solid shows one exit: the first.

**Profile.** dev (`test` profile, unoptimized): release at opt-level 3
was OOM-killed compiling `sweep`'s and `editor-core`'s `all` test
crates in this container. Every timing below is dev.

Counts are door asks: a body validated twice is counted twice
(every refusing body here is, so refusal counts are even).


## 1. `a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving` — PARTIAL (31 hold, 11 MOVED, 0 SAME)

Enumerated as the row's latest measurement section scoped it: the 42
census tests (`census-c2a0c41f40.json`) of the plane × cylinder edge
bucket in its nine modules (kinds `{Plane, Cylinder}`, shape
`.../Edge`). All 42 tests pass. 943 door asks: 897 `Embedded`, 46
refused.

| witness | f64 asks | Interval asks | exit (first refused pair) |
|---|---|---|---|
| 31 tests (every one listed in the census bucket but the 11 below) | all `Embedded` | all `Embedded` | — |
| `band_closed_mixed_chain_names::every_edge_of_a_rounded_pocket_fillets_at_its_closed_form` | 9 E, 2 R | — | `Departure` across edge, depth 40: plane `Of[Curve, corner]` (the one-run reading) × cylinder `Of[Side]`, vertex `56v1` in reach; both presented, not parted |
| `band_open_mixed_chain_shapes::a_compound_corner_of_two_arcs_builds` | 14 E, 12 R | — | plane `Structural@beside_curve` (unread corner, `21v1`) × torus `Of[Side]`, depth 40: row 4's exit |
| `band_closed_mixed_chain::…_removes_pappuss_volume_at_interval` | — | 4 E, 4 R | plane `Of[Curve]` × cylinder `Of[Side]` depth 40 (2); pair budget at plane × cylinder `Of[Side]` both (2) |
| `band_closed_mixed_chain_shapes::a_lattice_drawn_pockets_mouth_off_the_origin_fillets_whole` | 16 E | 12 E, 2 R | plane `Of[Side]` × cylinder `Of[Side]`, no vertex, depth 40 |
| `band_closed_mixed_chain_shapes::a_lattice_drawn_rounded_plate_fillets_whole` | 10 E | 4 E, 4 R | plane `Of[Curve]` × cylinder `Of[Side]`, depth 40 |
| `band_closed_mixed_chain_shapes::turned_and_moved_rounded_rectangles_chamfer_whole` | 20 E | 8 E, 8 R | cylinder `Of[None]` × plane `Of[Side+Point]` (two pieces), depth 40 (6); `Budget(Depth)` (2) |
| `band_mixed_corner_reach::the_short_and_close_witnesses_build_at_their_closed_forms_at_interval` | — | 49 E, 2 R | `Budget(Depth)` `7v5`/`18v1` (walk's own floor, trace stale) |
| `band_mixed_rim_shared_supports::an_outline_through_a_disc_of_a_few_arcs_fillets_at_pappus` (405 s) | 10 E | 4 E, 4 R | `Budget(Pairs)`: plane `Of[Side]` × cylinder `Of[Side]` at depth 37 |
| `band_open_mixed_chain::an_l_plates_rounded_corner_run_fillets_whole_at_interval` | — | 6 E, 2 R | plane `Of[Point+Side]` × cylinder `Of[Side]`, depth 40 |
| `band_open_mixed_chain_shapes::a_turned_l_plates_run_builds_at_interval` | — | 4 R | cylinder × cylinder `Departure` (2), `Budget(Depth)` (2) |
| `band_open_mixed_chain_shapes::two_arcs_in_one_run_build` | 30 E | 2 E, 2 R | plane `Of[Point+Side]` × cylinder `Of[Side]`, depth 40 |

**Cause.** The row's exit (`leaves_line` refusing at the tangent vertex,
the plane `Local` in every cell holding it) describes no exit: in every
traced refusal the plane is presented (by the one-run reading or as its
corner's two pieces) or is `Structural` at `beside_curve`'s unread
corner. At `f64` two tests still refuse: one is row 4's two-curve corner,
the other a pair `departure` presents on both sides and no separator
parts. Nine refuse only at `Interval`, all with both faces presented and
unparted at the floor (or at the walk's own budget).

## 2. `a-cell-holding-two-converging-walls-is-left-to-a-smaller-cell-that-never-comes` — SAME (8 of 12 tests; 2 MOVED; 2 mixed; none holds)

Enumerated: the row's seven traced tests and the seam variant by name,
plus every cylinder-bucket edge test of the three modules it names only
(`reach_split_gate_window` 1, `split_section_rings` 2 where the row's
count implies one, `winding_rows` 1): 12 for the row's 11. All pass
except one timed out (below). `Local@5148` is `beside_curve`'s last arm
(`None => Local`), the row's site; `Local@0` any other `Local`.

| witness (dev s) | f64 asks | first refused pair(s) | status |
|---|---|---|---|
| `mesh::all winding_rows::a_band_narrower_than_its_clearance_meshes_within_its_certificate` (16) | 14 E, 3 R | plane `5v3` `Of[Curve]` × cylinder `6v3` `Local@5148`, vertex `5v3` in reach, depth 40 | SAME |
| `band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end_builds_in_every_op` (145) | 11 E, 6 R | 4: plane `7v5` × cylinder `10v1`, both `Local@5148`; 2: plane `6v1` × cylinder `7v5`, both `Of[Curve]`, not parted | SAME 4, MOVED 2 |
| `band_turn_overrun_fillet::a_fillet_turn_builds_at_the_chamfers_band_and_escalates_in_its_own…` (1.6) | 10 E, 2 R | plane `2v1` `Of[Point+Side]` × cylinder `9v1` `Local@5148` | SAME |
| `band_turn_overrun_fillet::the_sweep_builds_every_convex_overrun_at_the_probes_closed_forms` (1,210) | 1,080 E, 54 R | mostly cylinder `Local@5148` × plane `Of[Side]`; a few both presented (`Of[Side]` × `Of[Curve]`) or `Local@0` | SAME (dominant) |
| `band_turn_overrun_fillet_model::the_model_reads_the_box_corner_by_hand_and_every_witness` (27) | 67 E, 4 R | plane `2v1` `Local@5148` × cylinder `9v1` `Of[Side]` | SAME |
| `bisector_lane_stubs::a_wall_stored_far_off_its_faces_builds_at_the_closed_form` (132) | 22 E, 8 R | cylinder `5v1` `Of[Side]` × cylinder `8v3` `Local@5148` | SAME |
| `split_across_a_revolve_seam::a_plane_touching_a_bore_rim_at_its_seam_splits_alike_under_either_normal` (23) | 3 E, 8 R | 4: cylinder × plane, both `Local@5148`, two vertices in reach; 4: vertex alone, cylinder `Local@0` × plane `Of[Point]` | SAME 4, MOVED 4 |
| `split_across_a_revolve_seam::a_plane_touching_a_bore_rim_splits_alike_under_either_normal` (160) | 17 E, 64 R | about 40 with a side `Local@5148` (the other `Local@0` or `Local@5148`); 24 the **both-stuck return** (`stuck_together`, cylinder and plane both `Structural` at `beside_curve`'s unread corner, same vertices, no split) | mixed |
| `split_section_rings::a_plane_through_a_seam_corner_is_one_section_face_per_half` (147) | 24 E, 4 R | cylinder × plane, both `Local@5148` | SAME |
| `split_section_rings::a_split_across_a_ringed_wall_mints_each_segment_on_one_curve` (1) | 5 E, 4 R | the **both-stuck return**: cylinder × plane both `Structural` at the unread corner (`16v1`; `14v3`) | MOVED |
| `tang_circle_cylinder::parallel_cylinders_that_pierce_build_at_the_closed_form` (41) | 56 E, 30 R | mostly plane `Structural@beside_curve` (unread corner, `14v1`/`16v1`/`9v1`) × cylinder `Local@0` or `Of[None]`, depth 40; 2 with plane `Local@5148` | MOVED |
| `reach_split_gate_window::a_cut_clear_of_the_faces_window_splits` (**timed out at 2,400 s**, dev; asks to then) | 378 E, 63 R | `Local@5148` on one side (torus × cylinder, plane × cylinder); cylinder × plane both `Of[Curve]` not parted; 7 the both-stuck return | mixed |

**Cause.** Still the row's for most refusals: `beside_curve`'s last arm
reads `Local` and the pair splits to the floor. Two other exits recur
across the row's tests and are not its cause: `beside_curve`'s unread
corner typed `Structural` (MOVED there in `tang_circle_cylinder`; in two
tests both faces are stuck at the same vertices and `departure` returns
at the both-stuck return with no split), and two presented curved faces
(`Of[Curve]` × `Of[Curve]`) that no separator parts. The walk stops each
solid at its first refused pair, so a test marked SAME may also hold the
other exits further in.

## 3. `a-vertex-alone-quadrant-a-cell-holds-along-one-edge-has-no-width-to-depart-across` — HOLDS (4 of 4)

| witness | asks | verdict |
|---|---|---|
| `topo::all split_through_an_apex::a_split_through_an_apex_closes_each_corner_of_its_section_on_its_own` | 260 f64 | all `Embedded` |
| `sweep::all join_pierce_runs_sweep::a_shared_vertex_fan_reads_its_cuts_from_its_own_first_entry` | 70 f64 | all `Embedded` |
| `sweep::all join_rc_probes::reflex_corner_edge_in_face_poses_build_every_op_undeclared` | 220 f64 | all `Embedded` |
| `sweep::all band_mixed_vertex::the_odd_edge_with_one_other_chamfers_at_the_flush_fixture` | 9 f64 | all `Embedded` |

**Cause.** No exit: the no-width quadrant no longer reaches a refusal on
this tree. Not traced which unit reads it (the remetering of `embed/remeter`
is in this tree's base).

## 4. `a-corner-of-two-curves-is-read-as-no-run` — SAME (2 census tests refuse at the row's exit; 3 unit pins as pinned)

| witness | result | exit |
|---|---|---|
| `band_closed_mixed_chain_shapes::a_four_arc_barrel_fillets_whole` (60 s) | passes; f64 3 E 2 R, Interval 2 E 2 R | `Uncertified{Departure}` plane `1v1` × torus `15v1` across `29v1`, depth 40: plane `Structural(Vertices[20v1])@beside_curve` (unread corner), torus `Of[Side]` |
| `band_open_mixed_chain_shapes::a_compound_corner_of_two_arcs_builds` | passes; f64 14 E 12 R | the same exit, plane `1v1` stuck at `21v1`, torus `16v1` |
| `self_intersection_proves_injectivity::a_support_face_c1_through_a_vertex_is_embedded_at_its_tangent_joints` | passes, 19 f64 asks `Embedded` | the barrel is not among its bodies (the row's acceptance is that it comes back there) |
| `injective::presentation_rows::a_curved_next_edge_that_comes_back_into_r` | passes | stays unread, as pinned |
| `injective::presentation_rows::two_arcs_of_one_circle_are_read_on_through_their_vertex` | passes | pins `Structural` |
| `injective::presentation_rows::an_arc_of_one_circle_that_does_not_continue_the_shared_arc_is_not_read` | passes | pins `Structural` |

**Cause.** Still the row's: a plane corner where an arc gives way to an
arc is unread, `beside_curve` types the plane `Structural` at that vertex,
and the torus is presented, so it is not the both-stuck return; the
pair splits to the depth floor. The barrel now also refuses at
`Interval` (same pair, same exit).

## 5. `a-lunes-cavity-refuses-its-shell-at-interval` — HOLDS (3 of 3)

The row's pin `a_two_arc_lunes_hollow_is_refused_by_its_shell_at_interval`
does not exist on this tree: STUCK re-pinned it as
`a_two_arc_lunes_hollow_holds_at_both_scalars_in_every_placement`
(asserting `Embedded` at both scalars, as built, turned, a hundred units
out and mirrored; its doc: red if two parts stuck at different vertices
are refused without a split, the `Interval` shell then refusing
`CavityUncertified`).

| witness | result | asks |
|---|---|---|
| `self_intersection_proves_injectivity::a_two_arc_lunes_hollow_holds_at_both_scalars_in_every_placement` (35 s) | passes (the `Interval` hollow builds: its shell's cavity check certifies) | 6 f64, 5 Interval, all `Embedded` |
| `…::a_two_arc_lune_holds_at_both_scalars` | passes | 3 f64 `Embedded` |
| `…::a_two_arc_lunes_hollow_holds_turned_six_ways` (106 s) | passes | 3 f64, 24 Interval, all `Embedded` |

**Cause.** No exit. The `CavityUncertified` at `Interval` was
`departure`'s both-stuck return: with that return narrowed to a common
point (`stuck_together`) the cavity certifies, as EMBED's log of
2026-12-01 found with the probe's switch. `one_conic` was not traced
(nothing refuses).

## 6. `a-cell-whose-side-lies-a-rounding-off-a-curved-edge-reads-local-at-every-depth` — SAME (the one witness left)

| witness | result | exit |
|---|---|---|
| `…::a_drum_of_radius_0_7_runs_out_of_depth_off_its_half_circle` (7.5 s) | passes, i.e. still `Budget(Depth)` with cells refused (the test asserts it) | depth 40: disc `1v3` `Of[Curve(XHi)]` (the half-circle at `u = 0.35`) × half-annulus `2v1` `Local`, cell `u (0.35000000000000003, 0.35068359375)`, `v (0.0164, 0.0178)`, near edge `e[0]/[0]`, no vertex |
| `…::the_collinear_cap_drum_itself_runs_out_of_depth_off_its_half_circle` | passes (pins `Holds`) | — |

The drum's own door ask (the revolve before `ring_on_cap`, which the
test's helper validates) is `Embedded`; the hand-drawn drum is asked by
the test's `injective` call, not at a door. The receipt's refused count
is not printed by the passing test, so it is not recorded here.

**Cause.** Still the row's: the half-annulus's cell lies a rounding off
the half-circle it does not hold and is read `Local` at the floor. The
`Local` is not `beside_curve`'s last arm nor `unread` (re-run on the
second build: `Local@0`); `graph_read`'s run choice, the row's raising
site, was not instrumented, so the site is consistent with the row but
not confirmed by name.

## 7. `a-plane-cell-holding-an-arc-and-a-line-across-a-thin-face-reads-local` — PARTIAL (10 hold, 1 MOVED)

Enumerated from the census: plane × plane `Uncertified/Departure/Edge`
tests of `wedge_end_doors` (7, where the row says five plus
`a_cut_across_a_tangent_seam…`: one more than its six, not resolved),
`review_must_carry_rule_r*_probes` (2) and
`a_short_shallow_strut_between_wide_walls_is_a_corner` (2): 11.

| witness | asks | verdict |
|---|---|---|
| 10 tests (all but the one below) | 1 to 75 f64 each, 152 in all | all `Embedded` |
| `wedge_end_doors::a_plane_tangent_to_a_hole_answers_every_op` | 6 f64 | 5 E, 1 R: `Uncertified{Departure}` at vertex `5v1`, plane `2v3` × cylinder `7v1`, depth 40; both presented `Zero::Point` at `5v1` (rectangles `0.0013 × 0.0003` and `0.0031 × 0.0039`, no shared edge near), not parted |

**Cause.** The row's exit (a three-edge plane cell across a thin face
read `Local`) describes no refusal: the census's plane/plane exits are
gone. The one refusal left is a vertex-alone pair where the plane is
tangent to the hole's cylinder (by the fixture's name), presented on both
sides and parted by no plane through the vertex; not this row's.

## 8. `two-plane-faces-on-one-line-through-a-vertex-they-share-alone-refuse-at-interval` — HOLDS (2 of 2)

| witness | result | asks |
|---|---|---|
| `…::a_wall_holds_against_a_face_at_a_vertex_mid_ruling` (9 s) | passes: asserts `Holds` at f64 with `same_class` at `Interval`, the f64 door `Embedded`, `holds_at_both` of the whole body, on and off the grid, as built, turned and far | 28 f64, 22 Interval, all `Embedded` |
| `…::a_wall_holds_against_a_face_at_a_vertex_mid_ruling_as_built` | passes | 4 f64 `Embedded` |

**Cause.** No exit: the `Interval` refusal of `half_rod_on_a_block` is
gone, as the row's 2026-11-23 note found on the landing branch this
tree is based on. The plane faces alone were not asked separately; the
whole body at `Interval` holds, which includes the pair.

## 9. `the-line-edges-plane-bisects-by-headings-read-off-the-rectangles-middle` — MOVED

| witness | result | asks | exits |
|---|---|---|---|
| `parallel_cylinder_join::seams_lying_on_the_walls_read_the_axes_across_the_region` (67 s) | passes | 189 f64: 147 E, 42 R | see below |

The 42 refused asks, by first refused pair:

- **16**, cylinder `3v1` `Of[Through]` × plane `7v5`
  `Structural@beside_curve` (unread corner at `11v1`/`12v1`), at the
  shared vertex alone, depth 40;
- **10**, cylinder `1v3` `Local` (not `beside_curve`'s last arm) × plane
  `2v1` `Structural@beside_curve` at `7v1`/`9v1`, across edge `16v1`,
  depth 40;
- **4**, cylinder `3v1` `Of[Past]` × cylinder `5v5` `Local` (not the last
  arm), across `15v1`, depth 40;
- **12**, **`departure`'s both-stuck return** (`stuck_together`, both
  parts `Structural`, no split, at the root cells): plane × cylinder
  pairs both stuck at `beside_curve`'s unread corners at the same two
  vertices (`2v1`/`3v1` across `11v1` at `10v1`,`14v1`; `1v3`/`3v1`;
  `1v1`/`4v1`; `3v3`/`4v3` across `20v3` and `22v3`).

**Cause.** No traced exit is the row's (two presented cylinders across a
line edge under the wrong bisector): the test's first refusals are all at
a plane face's unread corner, typed `Structural` by `beside_curve`.
Because the walk stops each solid at its first refused pair, this does
not show the bisector's pairs are gone, only that none is first.
