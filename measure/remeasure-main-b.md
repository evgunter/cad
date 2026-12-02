# EMBEDCHART re-measure on MAIN, lane b

Tree: `origin/main` at `8333efd57` (later than the dispatch's `6bc8d9a623`),
merged into `origin/embedcorner/remeasure-main` (EMBEDCORNER's port of the
census door and the departure trace), plus one `MEASUREMENT ONLY:` commit of
this lane: `beside_curve`'s unread-corner arm writes the corner's edges into
departure's note (`cx=` / `cy=`: per vertex, each edge's carrier, its chart
image on this face — `iso`, `harm`, `wall`, `focal`, or `unread`, which on a
plane only means no chart image — and `S` if on the shared cell). Never merged.

## How the question was asked

- `TMP_GATE=1`: every solid finished at rest is asked `clearance::embedded`
  (strict bound, depth 40, 65,536 pairs) at its own scalar, printed, never
  acted on (`TMPGATE`); every refusal any walk raises prints `TMPREFUSE` with
  its site, depth, departure's return and both presentations. A refusing
  ask is attributed the last `TMPREFUSE` before its `TMPGATE` line.
- **Classes** (`measure/remeasure-main-b/*.cls`, by `cls.py`): `corner` = the
  refusing cell has a face `Structural` at `beside_curve`'s unread-corner arm;
  `other` = any other exit. A witness is SAME if all its refusals are
  `corner`, MOVED if none, MIXED if both. Per-witness exits: `*.summ`.
- **Build: dev profile at `CARGO_PROFILE_DEV_OPT_LEVEL=1`** (release `all`
  binaries were OOM-killed in such a container; opt 1 kept the walk tolerable).
  `sweep` `all` 11.7 min cold, 9.3 min after the harness commit; `mesh` +
  `editor-core` `all` 18 min; `topo --lib` 8 min. Runs `--exact --nocapture
  --test-threads=1`, one test per process, from the crate directory; times in
  `results.tsv` (opt 1, contended by builds). The tour walk is `--release`.
- Counts are of asks; most bodies are asked more than once.

## 1. `departure-reads-no-curved-corner-off-its-shared-edge` — PARTIAL

Enumerated: the row's suite pins (4, the tee included as the row's "now
holds"); the cone corners of its 2026-11-23 section (7; `reach_probes::a_cone_face_met…` is `mesh`'s);
the 12 partner tests of its 2026-11-22 section; and the 49-test cylinder
bucket of 2026-11-21, **not enumerable exactly** (the trace that picked the
49 is not on any branch): taken as the census rows
(`measure/gate/census-c2a0c41f40.json`) of the section's ten named families
in the cylinder/plane and cylinder/cylinder `Departure` buckets (45 sweep
tests, 6 of them also partner tests) plus `topo`'s two `node_probe_rows`.
Two census names are gone from main: `bisector_nodes::a_rim_vertex_on_a_node_refuses_as_a_node_on_the_boundary`
(not measured) and `parallel_cylinder_join::a_rod_tipped_off_parallel…_takes_a_decided_door`
(measured as `…_is_read_as_skew`). 64 witnesses in all.

| set | witnesses | HOLDS | SAME | MIXED | MOVED |
|---|---|---|---|---|---|
| suite pins | 4 | 1 (off-axis snowman) | 3 | – | – |
| cone corners | 7 | 1 | 4 | 1 | 1 |
| partners, sweep | 7 | – | 3 | 4 | – |
| partners, editor-core | 5 | 2 | 2 | – | 1 |
| cylinder bucket, sweep (beyond the partners) | 39 | 2 | 22 | 10 | 5 |
| cylinder bucket, topo | 2 | – | 2 | – | – |
| **total** | **64** | **6** | **36** | **15** | **7** |

Per witness: `remeasure-main-b/row1.cls`.

**The suite pins.**
- `a_cap_joining_arcs_of_two_ellipses_refuses_at_their_corner` (the pencil):
  passes; 16 of 32 f64 asks and 12 of 20 Interval asks refuse, every one at
  **departure's both-stuck return**, depth 0: cylinder or cone wall ×
  the cut cap, both `Structural` at the unread-corner arm. The cap's corner
  is two `Ellipse` edges, `not_one_conic` ≥ 1 (the cylinder's section arc
  against the cone's). SAME.
- `a_lunes_hollow_with_its_seam_off_the_equator_refuses_across_the_seam`:
  2 of 6 asks refuse at the both-stuck return, sphere `7v1` × sphere `8v1`
  across `12v1`; each corner is the seam circle (`iso`, shared) meeting an
  off-axis circle with no chart image. SAME (the meridian-meets-off-axis
  corner of the title).
- `off_axis_sphere_bodies_hold_within_a_small_walk` (renamed from
  `…_cost_what_mains_walk_costs`): passes, 46 of 46 asks `Embedded`. **The
  off-axis snowman now holds.**
- `a_cylinder_cylinder_tee_…_holds_where_two_arcs_of_its_ellipse_meet`: all
  18 f64 asks hold; **1 of 7 `Interval` asks refuses** at the both-stuck
  return, wall `4v1` × mitre `5v9` across `3v5`, the wall's corner two
  harmonic `Ellipse` arcs, `not_one_conic=3` (a held body carries no stated
  carrier, so the two arcs of one ellipse are not read as one).

**The cone corners.** `two_cones_through_one_apex_*` (2), `every_op_on_a_cone_wall…`
and `mesh reach_probes::a_cone_face_met_on_its_axis…`: SAME site (both-stuck,
unread-corner arm), but the pair is now cone × **plane** (section caps):
on the plane a line meets a section ellipse, on the cone a ruling meets a
`focal` arc; vertex-alone ones for the apex pair (`shared: Vertex(8v1)`).
`reach_cone_root_lane::every_op_on_a_cone_wall…` timed out at 1,500 s (opt 1;
20 s release on the row's run): 37 E, 13 R seen, all at the corner.
`an_upright_cone_splits…`: MIXED (100 corner, 2 at depth 40 with the cone
`Local` at `present_line_corner`/`unread`). `a_plane_moved_to_the_apex_band…`
HOLDS. `a_needle_cone_cut_off_its_apex…` MOVED: 5 refusals at depth 40
(`Budget(Depth)` and one `Budget(Pairs)`), the cone `Structural` at
`unread` (its section arc presented as a curve: EMBEDCONE's
`a-cones-section-arc-is-presented-as-a-curve-by-no-reading`) against the
plane `Of(Curve)` / `Local@graph`.

**The partners.** The six sweep ones and `emit_union_seam_rank`,
`intent_s6_d_tangency` refuse with the plane `Structural` at the unread
corner, its corner two `Circle` arcs (one shared), against the cylinder
`Local` at `present_chart_in`'s `!sides_are_the_faces` arm (line 2876, a
reflex corner) or presented; they run to depth 40 (`split:unpresented`),
not the both-stuck return. The MIXED ones add a distance walk's
`Budget(Depth)` or cylinder × cylinder `Local@present_chart_in` pairs.
`review_m5_pr9…` and `m10_di_dual_corpus…` hold at every ask (m10 **fails as
a test without the harness**, see Broken); `m4_pr8_corpus_interval…` MOVED:
one Interval ask, cylinder `Of(Side)` × sphere `Of(Corner)` unparted at depth 10.

**The bucket.** 22 SAME: the both-stuck return at depth 0–3, both faces at
the unread corner, the corner two harmonic `Ellipse` arcs (the node's two
ellipses), or a seam line (`iso`) and an ellipse, on cylinder × cylinder;
on the plane, two ellipses or an ellipse and a line or circle. The 2
`node_probe_rows` (topo) are this exactly. 5 MOVED: `a_half_rods_rim…`,
`a_prism_edge…` (both presented, unparted at depth 40: cylinder `Of(None)` ×
plane `Pair(Point,Point)`), `a_wall_stored_far…` (`Local` at
`beside_curve`'s last arm, depth 40), `a_rod_glued_in_its_bore…`
(`present_chart_in` `Local` + distance budget), `a_concave_band…`
(`present_plane` `Local`, depth 40). `the_rim_crossing_rods…` (MIXED) also
refuses at the both-stuck return at depth 12–13 with the cylinder
`Structural` at `present_curved`.

**Cause.** The row's corner shapes are still what refuses: a corner of two
different conics on a plane (the pencil's two ellipses, the nodes' two
ellipses), on a cylinder (two node ellipses) and on a sphere (the lune's seam
and an off-axis circle), almost always at **departure's both-stuck return**
at depth 0. What moved: the off-axis snowman holds; the cone corners are now
cone × plane; the partners' cylinder side is no longer the corner but
`present_chart_in`'s reflex arm. A spiric wall continued onto its next arc
now has instances: see row 2 (the torus side of `germ_plane_torus_spiric`).

## 2. `curved-presentation-reads-plane-and-cylinder-images-only` — PARTIAL (1 holds, 12 SAME, 2 MOVED)

Enumerated by name from the row's sections: the two cone cavities
(2026-11-18), the spline-section group's named row, the seven plane/torus
census instances (2026-11-22), the three plane/cone instances (2026-11-21),
`every_loop_of_a_door_built_curved_face…` (2026-11-23 sighting), and the
Villarceau unit row. The 24 cone/cone census tests were not re-run: the cone
image they wanted landed and the row hands what is left of them to other
rows (the three traced ones overlap row 1's cone set above). 15 witnesses
(the spline group's 37 tests by its named row only); per witness
`remeasure-main-b/row2.cls`, exits `row2.summ`. All f64.

| witness | asks | exit |
|---|---|---|
| `sf2b_r2_probes::r2_a_conical_wedge_hollows…` | 12 E, 4 R | both-stuck, depth 0: cavity cap plane `6v1` × cone `9v1` across `17v1`; plane corner `Line`+`Nurbs` (shared), cone corner `Circle`(iso)+`Nurbs` (no image) — SAME |
| `shell7_seam_corner::a_three_quarter_turn_cone_frustum_hollows` | 2 E, 3 R | the same pair, edge and exit — SAME |
| `mesh lift_probes::the_spline_section_bodies_read_lifts_that_close` | 4 E, 2 R | both-stuck, depth 0, cylinder × sphere: `Structural` at `unread` (shared `Nurbs` no reading reads) / at the unread corner (`Nurbs`+`Nurbs`, `Line`+`Nurbs`) — SAME |
| `germ_plane_torus_spiric::the_donuts_spiric_poses…` | 67 E, 42 R | both-stuck, depth 0, both at the unread corner: plane `Line`+`Spiric` (no image); torus two `Spiric` `wall` arcs (one shared) — SAME |
| `germ_plane_torus_spiric::the_fat_corner_bars_lens…` | 25 E, 240 R | the same, plane × plane too (`Line`+`Spiric` at an edge or a vertex alone) — SAME |
| `germ_plane_torus_frame::a_nearest_tie…`, `germ_torus_doors::a_chord_across_the_hole…`, `mesh lift_probes::a_ring_sits…`, `lift_probes::every_loop_of_a_door_built…`, `reach_probes::a_torus_wall_holding_a_spiric_ring…`, `reach_probes::a_ring_stored_a_period_away…` | 7/3, 2/1, 59/3, 101/3, 19/12, 76/21 (E/R) | both-stuck at **depth 7–13**: plane `Structural` at the unread corner (`Line`+`Spiric`), torus `Structural` at **`leaves_graph`** — SAME on the plane's side |
| `mesh reach_probes::ringed_curved_faces_that_still_refuse_answer_by_cause` | 81 E, 24 R | the cone `1v1` pair the row traced no longer refuses; refusals are torus `leaves_graph` × plane (spiric, depth 19–20) and the distance walk's `Budget(Depth)` — MOVED |
| `a_ring_on_a_cone_face::a_box_edge_through_a_cone_wall…` | 90 E | HOLDS |
| `mesh split_rulings::a_run_on_a_cone_face_cut_by_an_oblique_plane_meshes` | 14 E, 3 R | both-stuck, depth 8: plane `Structural` at `present_curved`, cone at the unread corner (a shared `focal` arc and a ruling) — MOVED, to EMBEDCONE's `a-cones-section-arc-is-presented-as-a-curve-by-no-reading` |
| `topo injective::focal_rows::a_focal_image_is_presented_as_a_curve_on_no_chart` (the Villarceau row, renamed) | – | passes: a focal image on a torus still has no form — SAME (pinned unread) |

**Cause.** Still the row's: every refusal of the cone cavities, the spline
group and the plane/torus set is a face whose edge's image no reading reads
(`Nurbs`/`Projected` on the cone and plane, `Nurbs` on the cylinder and
sphere, `Spiric` bounding a plane), almost all at **departure's both-stuck
return**. Two things moved beside it: on a torus the spiric `wall` image is
read, so the torus side now exits either at a corner of two `wall` arcs
(row 1's "spiric continued onto its next arc", which now has instances) or
at `leaves_graph` at depth 7–20; and the plane/cone instances no longer
refuse on their cone pairs.

## 3. `a-generic-mirror-refuses-at-interval-a-body-that-holds-at-f64` — HOLDS

| witness | test | asks |
|---|---|---|
| `self_intersection_proves_injectivity::the_ring_and_the_block_hold_mirrored_across_a_generic_plane` | pass (asserts `Holds` for wall × each vertex-alone face and the whole body, both scalars, on and off the grid; the ring at both scalars; both across an axis plane) | 16 f64 E, 7 Interval E |
| `self_intersection_proves_injectivity::a_flap_through_the_mirrored_rings_wall_never_holds` | pass (`Violated` at both scalars) | 4 f64 E, 2 Interval E |

**Cause.** Both halves of the title hold on main as the row's 2026-11-24 and
2026-11-30 sections say; nothing in either test reaches a refusal.

## 4. `the-lily-lantern-refuses-departure-on-its-cone-torus-pair-in-a-tilted-frame` — HOLDS

The tour walk (`demos/tour`, `cargo run --release --example embed_walk`,
ε 1e-9, `TMP_GATE=1`), 929 s: `remeasure-main-b/walk.txt`.

| witness | verdict | receipt |
|---|---|---|
| `lily/lily_lantern` | `Embedded` | cand 14, disc 1,498, refused 0, splits 1,484 |
| the walk | 82 of 85 hold | the three `bench*` assemblies `Crosses (1v1, 8v1)`, as every walk since the row was filed |

Of the 1,924 gate asks the tour's finishes made, 5 refuse, none in the lily
stop (three in `hollowtorus`, two `Budget(Pairs)` in `twopeg_apart_q`).

**Cause.** The row's refusal (`3v1 × 12v1` across `19v1`, `Departure`) is
gone on main, as the collinear-cover lane's 2026-11-23 note predicted from
PR 7322's joint. The lantern's candidate count is 14 where the row's runs
read 33, so its body is not the one the row traced; whether the cone-torus
pair is still a candidate was not printed.

## Summary

| # | row | status | counts |
|---|---|---|---|
| 1 | `departure-reads-no-curved-corner-off-its-shared-edge` | PARTIAL | 64: 6 hold, 36 SAME, 15 MIXED (SAME and other exits), 7 MOVED |
| 2 | `curved-presentation-reads-plane-and-cylinder-images-only` | PARTIAL | 15: 1 holds, 12 SAME, 2 MOVED |
| 3 | `a-generic-mirror-refuses-at-interval-a-body-that-holds-at-f64` | HOLDS | 2 of 2 |
| 4 | `the-lily-lantern-refuses-departure-on-its-cone-torus-pair-in-a-tilted-frame` | HOLDS | the lantern `Embedded`; walk 82 of 85 |

## Broken on this tree (not the harness: each fails with `TMP_GATE` unset)

- `sweep a_vertex_on_a_grazing_plane::the_split_reads_a_grazing_vertex_against_its_section`
  (`a_vertex_on_a_grazing_plane.rs:194`, the quadrature's pads `6.2e-7 + 5.0e-6`
  pass `4e-6`) and `…::the_boolean_reads_a_grazing_vertex_against_its_section`
  (`:396`, `ClassificationInvariant`: "a line whose ends straddle a plane
  face's plane was answered with no crossing strictly inside it and no
  window"), dev profile at opt 1.
- `editor-core m10_di_dual_corpus::at_rest_census_verdicts_match_f64_at_interval`
  (`m10_di_dual_corpus.rs:228`: `loft_prism`'s census disagrees across
  scalars), dev profile at opt 1.

Not checked against hosted CI or another profile; reported, not traced.
