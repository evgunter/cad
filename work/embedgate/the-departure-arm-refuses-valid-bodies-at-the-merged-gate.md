---
id: the-departure-arm-refuses-valid-bodies-at-the-merged-gate
kind: issue
title: The departure arm refuses about 320 valid bodies at the at-rest gate on the merged head (edge and vertex)
status: open
opened: 2026-12-06
priority: P0
cost: H
---

## Finding

Measured on `embedgate/gate` (main merged 2026-12-06) by the census in `the-at-rest-gate-certifies-embedding`'s `## Measured (lane C, 2026-12-06)`, harness `embedgate/gate-measure`.

With the gate on, the departure arm refuses these valid bodies'
embedding (`EmbeddingUncertified`, `Uncertified { arm: Departure }`):
140 tests observed. Of those, 70 are outside `sweep::all` and 24 in its
1-in-10 sample, so about 320 workspace-wide once extrapolated. Plus 5
asks in the tour walk (4 at an edge, 2 Torus/Torus, 1 Sphere/Nurbs;
names in the gate row).

| shared cell | faces' kinds (first refusal of each test) | tests | cheapest test |
|---|---|---:|---|
| edge | Cylinder/Plane | 18 | `editor-core::all` `intent_s6_e_traced_on_a_face::a_hole_parallel_to_the_face_by_value_only_asks_for_the_axis` |
| edge | Plane/Plane | 18 | `topo::all` `contact9_side_codes::a_pierce_reads_a_dipping_edge_at_its_far_vertex` |
| edge | Plane/Cylinder | 11 | `intent_s6_d_tangency::a_boss_on_a_revolved_band_is_unproven` |
| edge | Cone/Plane | 10 | `a_cone_apex_on_a_plane_through_it::a_wedge_cut_along_two_rulings_through_its_apex_refuses_two_apex_vertices` |
| edge | Cylinder/Sphere | 9 | `mesh::all` `spline_section_trims::a_turned_ball_against_a_cylinder_meshes_on_a_loop_round_its_pole_axis` |
| vertex | Plane/Plane | 9 | `topo::all` `vertex_on_edge_records::a_split_at_the_crossing_records_its_vertex_on_the_other_edge` |
| edge | Cylinder/Cylinder | 8 | `intent_s6_d_tangency::a_tangent_arc_leaving_the_trace_proves` |
| edge | Torus/Torus | 7 | `germ_plane_torus_spiric::the_one_face_and_seamed_tori_s_spiric_poses_answer_as_the_donuts` |
| edge | Sphere/Cylinder | 7 | `a_crossings_path_cut_in_is_made_only_where_its_closing_is_total::a_rod_crossing_the_cut_face_is_no_section_a_meridian_turns_off` |
| edge | Plane/Torus | 6 | `lamina_annulus::a_second_ring_beside_a_ring_hosted_rim_is_metered_at_its_deepest_edge` |
| vertex | Sphere/Sphere | 5 | `step-import::all` `poles_inside_a_seam_region::the_side_cut_ball_flipped_whole_names_each_face_by_its_side_and_its_pole` |
| — | 20 more buckets of 1–3 tests | 22 | — |

None is traced to its cell. These are the 18 Nov census's class-2
buckets, still open after the first and second engine waves, and the
planar edge bucket (18) is the cheapest place to start. The second-order
arm refuses one more test
(`m10_2_measure::a_cusp_loft_document_gathers_with_its_nurbs_seam_unjudged`).

## Re-measured and traced on main `155ff74153` (2026-12-06)

By EMBEDCHART's lane `embedchart/departure-planar-edge`, on
`embedgate/gate-measure` with main `155ff74153` merged (PRs 8469, 8539,
8554, 8558 and 8575 in), dev profile, the gate refusing:
`origin/embedchart/departure-planar-edge-measure`, whose `TMP_TRACE`
prints at every departure refusal the pair, the cells, each face's
presentation, what every separator reads on each, and the exits taken
in `present_plane` and `present_chart`.

**Each bucket's cheapest test still refuses on the merged head**, the
same arm and kinds as the census, at these exits:

| bucket | witness | depth | exit | cause |
|---|---|---:|---|---|
| edge Plane/Plane (18) | `contact9_side_codes::a_pierce_reads_a_dipping_edge_at_its_far_vertex` | 2 | both planes `Structural` at the tip, the spike test's enclosure straddling 0; no lens | A |
| vertex Plane/Plane (9) | `vertex_on_edge_records::a_split_at_the_crossing_records_its_vertex_on_the_other_edge` | 40 | both planes `Local`: four line edges at one vertex | D |
| edge Cylinder/Plane (18) | `intent_s6_e_traced_on_a_face::a_hole_parallel_to_the_face_by_value_only_asks_for_the_axis` | 40 | cylinder `zero=None`, refined at every depth (tangent, `Seam`) | C |
| edge Plane/Cylinder (11) | `intent_s6_d_tangency::a_boss_on_a_revolved_band_is_unproven` | 40 | the same | C |
| edge Cylinder/Cylinder (8) | `intent_s6_d_tangency::a_tangent_arc_leaving_the_trace_proves` | 40 | the same | C |
| edge Cone/Plane (10) | `a_cone_apex_on_a_plane_through_it::a_wedge_cut_along_two_rulings_through_its_apex_refuses_two_apex_vertices` | 40 | the cone's cell at its apex names the apex's collapsed side, not the shared ruling on its `XLo` side; no separator signs the cone | EMBED (cones) |
| edge Torus/Torus (7) | `germ_plane_torus_spiric::the_one_face_and_seamed_tori_s_spiric_poses_answer_as_the_donuts` | 2 | both tori `Structural` at a shared spiric; no lens | — |
| edge Sphere/Cylinder (7) | `a_crossings_path_cut_in_is_made_only_where_its_closing_is_total::a_rod_crossing_the_cut_face_is_no_section_a_meridian_turns_off` | 40 | the sphere `Structural` at a vertex, the cylinder read by a projected NURBS curve | — |
| edge Plane/Torus (6) | `lamina_annulus::a_second_ring_beside_a_ring_hosted_rim_is_metered_at_its_deepest_edge` | 40 | the plane `Local` in `curved_walls`, refined at every depth beside a tangent (`Seam`) circle | EMBEDCORNER |
| vertex Sphere/Sphere (5) | `poles_inside_a_seam_region::the_side_cut_ball_flipped_whole_names_each_face_by_its_side_and_its_pole` | 40 | one sphere's cell at the pole is presented with the pole alone as its zero, the shared meridian at `u = 0` no side of it, and the meridians' plane reads it `None` (the other `At(Negative)`); the cell's `u` starts at `−5e-324`, and whether that is why the meridian is no side is untraced | — |
| edge Cylinder/Sphere (9) | `spline_section_trims::a_turned_ball_against_a_cylinder_meshes_on_a_loop_round_its_pole_axis` | 40 | across a shared projected-NURBS section edge (`Crease(Concave)`), both faces presented by a `Curve` zero; no plane or graph is offered (the edge is no line or conic) and neither carrier signs the other's cell (the first refusal; the test ran past 1,600 s at dev profile and was stopped) | — |

Rows filed for the causes traced to a cell (each with its witness):

- **A** `an-acute-two-line-plane-corner-reads-its-ray-and-its-pieces-through-a-cancelling-bisector`
  (P0): `present_plane`'s two-line corner at an acute angle.
- **B** `a-plane-face-whose-every-vertex-lies-in-one-cell-is-read-by-no-presentation`
  (P2): behind A on two of its witnesses.
- **C** `a-cell-beside-a-reflex-chart-corner-on-its-unshared-clip-names-no-zero`
  (P0): `zero_of` rule 3.
- **D** `a-plane-face-pinched-at-a-vertex-by-four-line-edges-is-local-at-every-depth`
  (P1): `present_plane`'s final arm.

The rows marked — are classified from one test each and not traced to
a line of code; they stay here.

**`topo::all` in full** (ci profile, 1,091 tests): 42 red with the gate
on, of which 8 at the departure arm: 7 at A (5 `contact9_side_codes`, 2
`sliver_shell_role`), 1 at D. The other 34: 19 `BoundaryMeetsItself` (the unrecorded
in-solid meetings), 10 `SelfContactUnread`, 2 budget refusals (one
`Pairs`, one `Depth`), and 2 whose assertion reads the gate's effect on
another op (`no_tilt_in_the_band_reaches_the_cone_corner_escalation`,
`the_fin_crown_is_a_solid_where_the_old_crown_crossed_itself`); none is
this row's. A measure-only reading
of A (`TMP_RAY` and `TMP_QUAD` on the measure branch) turns 5 of the 7
green and no other test red (`topo::all` 37 red against 42, the
difference exactly those 5); the other 2 stop at B.

## C read, 0 turned alone (EMBEDCHART, 2026-12-06)

Cause C is read by `embedchart/reflex-unshared-clip`
(`a-cell-beside-a-reflex-chart-corner-on-its-unshared-clip-names-no-zero`).
Of the three buckets' 22 tests in `editor-core::all` and `topo::all` (lane
C's lists were not committed; rebuilt at
`measure/reflex-unshared-clip/buckets.tsv` on
`origin/embedchart/reflex-unshared-clip-measure`, from those two crates
only), none turns: they wait on
`no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth`
(EMBEDSMOOTH) and
`a-grazing-planes-bodies-run-the-distance-walk-to-the-depth-floor`
(EMBEDWALK).

## Cause C landed (PR 8667, 2026-12-07)

The rule from `## C read, 0 turned alone` is on main. It turns no test alone. Its reach shows once `embedsmooth/no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth` (19 tests) and the EMBEDWALK distance-walk section (2) land: re-measure this umbrella then. EMBEDCORNER still holds causes A, B and D.

## Parked (2026-12-07)

Parked on the EMBEDSMOOTH Seam row, which holds 19 of the 22 tests left after cause C. Re-measure this row when that row lands. The 2 tests that wait on EMBEDWALK's distance walk (`a-grazing-planes-bodies-run-the-distance-walk-to-the-depth-floor`, P2) are counted at that re-measure. Causes A, B and D are EMBEDCORNER's.

## 2026-12-10: the seam rows read at second order (EMBEDSMOOTH)

Its blocker `no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth`
is built on `embedsmooth/tangent-seam`: a pair across a `Seam` that no
first-order separator parts is read at second order. On the s6_d/s6_e
bodies no reading refuses across a seam afterwards; the next exits are
concave creases between a cylinder and a plane beside the seam's vertex,
filed as
`a-concave-crease-between-a-cylinder-and-a-plane-beside-a-seams-vertex-refuses-departure`.


## Trigger fired (2026-12-19)

The row this was parked on, `a-concave-crease-between-a-cylinder-and-a-plane-beside-a-seams-vertex-refuses-departure`, closed with PR 9516 (EMBEDCORNER). Opened for the re-measure the park asked for; not re-measured yet.

## Adopted by EMBEDGATE (2026-12-22)

Ev asked for it in chat: it is EMBEDCHART's one open P0, that program's
orchestrator has stood down, and the gate's landing waits on this
family. The row is moved with its id and body unchanged. The
re-measure is owed on `embedgate/gate`'s current tip, together with the
landing census. Fixes in a curved face's presentation stay inside
EMBEDCHART's territory in `crates/topo/src/injective.rs`.

## Re-measured on the merged gate (2026-12-23)

Counted from the landing census on `embedgate/landing-census`
(`probes/landing-census/reds.tsv` and `causes.tsv`), at default eps, on
the gate with main merged in (`85793e605a`; PR 9894's head
`eb80d42a811` changes no result). A refusal first found on the gate's
older tip `9053a00a6d` was rerun on the merged gate where its set
allowed; `causes.tsv` counts the reruns by cause. Tests that run out of
time are not counted here: they have no verdict.

**The arm still refuses 188 tests that are green on main: 181 at first
order and 7 at second order.** That is of 303 refused in all. The slow
set is not finished, so both can grow. The 6 Dec figure of about 320 was
extrapolated from 140 seen; this one is a count of tests seen, so the
two are not a like-for-like fall.

| arm | shared cell | faces' kinds | tests | largest first groupings (`reds.tsv`) |
|---|---|---|---:|---|
| first order | vertex | Plane/Plane | 42 | V-THROUGH 18, SLIT-END 4, V-NEAR 4, V-ARC-CORNER 3 |
| first order | edge | Cylinder/Plane | 18 | ARC-RETURN 8, FILLET-TURN 4 |
| first order | edge | Torus/Torus | 18 | JUNCTION 9, TORUS-MERIDIAN 6 |
| first order | edge | Cylinder/Cylinder | 17 | JUNCTION 9, NODE 5 |
| first order | vertex | Cylinder/Plane | 15 | V-TANGENT 7, NODE 4 |
| first order | edge | Cylinder/Sphere | 14 | JUNCTION 7, BALL-WALL 4 |
| first order | edge | Plane/Plane | 12 | FLUSH 3, SMALL-FACE 2, REFLEX-THREE 2 |
| first order | vertex | Cylinder/Cylinder | 6 | V-TANGENT 5 |
| first order | edge | Plane/Torus | 5 | TORUS-FITTED 5 |
| first order | edge | Cone/Plane | 4 | CONE-APEX 2 |
| first order | edge | Cylinder/Torus | 3 | JUNCTION 3 |
| first order | either | ten more pairs of kinds | 13 | none over 2 tests |
| first order | not logged | kinds not logged | 14 | LUNES-SIDECUT 4 |
| second order | edge | Plane/Spindle | 5 | SPINDLE-RIM 5 |
| second order | edge | Nurbs/Nurbs, and one not logged | 2 | SPLINE-CUSP 2 |

The largest bucket has moved from an edge to a vertex: two planes that
share a vertex alone. JUNCTION, a curved face's corner on a section
edge, holds 30 of the 188 across six pairs of kinds.

**The twelve tests this row names, now:**

| test | 6 Dec bucket | now | cause |
|---|---|---|---|
| `a_pierce_reads_a_dipping_edge_at_its_far_vertex` | edge Plane/Plane | refused | SMALL-FACE |
| `a_split_at_the_crossing_records_its_vertex_on_the_other_edge` | vertex Plane/Plane | passes | |
| `a_hole_parallel_to_the_face_by_value_only_asks_for_the_axis` | edge Cylinder/Plane | passes, seen on `9053a00a6d` only | |
| `a_boss_on_a_revolved_band_is_unproven` | edge Plane/Cylinder | passes, seen on `9053a00a6d` only | |
| `a_tangent_arc_leaving_the_trace_proves` | edge Cylinder/Cylinder | refused, seen on `9053a00a6d` only | TIPS |
| `a_wedge_cut_along_two_rulings_through_its_apex_refuses_two_apex_vertices` | edge Cone/Plane | refused | CONE-APEX |
| `the_one_face_and_seamed_tori_s_spiric_poses_answer_as_the_donuts` | edge Torus/Torus | refused | TORUS-MERIDIAN |
| `a_rod_crossing_the_cut_face_is_no_section_a_meridian_turns_off` | edge Sphere/Cylinder | passes | |
| `a_second_ring_beside_a_ring_hosted_rim_is_metered_at_its_deepest_edge` | edge Plane/Torus | passes, 53 s where main takes about 1.5 s | |
| `the_side_cut_ball_flipped_whole_names_each_face_by_its_side_and_its_pole` | vertex Sphere/Sphere | refused, seen on `9053a00a6d` only | LUNES-SIDECUT |
| `a_turned_ball_against_a_cylinder_meshes_on_a_loop_round_its_pole_axis` | edge Cylinder/Sphere | no verdict in 600 s | not traced |
| `a_cusp_loft_document_gathers_with_its_nurbs_seam_unjudged` | second order | refused, seen on `9053a00a6d` only | SPLINE-CUSP |

`causes.tsv` regroups these by the exit each body leaves at, with the
owning row and lane of each.
