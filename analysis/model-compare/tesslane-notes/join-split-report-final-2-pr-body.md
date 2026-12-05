PR 7573: the PR body's changed sections, as text (head 56f3ec37d0). Sections not named here stand as in the body you hold.

**A side two faces both make, and a side of a triangle two faces both lay on only the points they share, is split where the patches join, once, in every patch that has it inside, at the foot on that face's own surface of the side's straight midpoint; the three rules that predicted the face across retire.** (Unchanged from the reviewed head: the census below is the pair trigger as reviewed.)

## The defect and the cure (changed bullets)

- **The census is the join's**, as reviewed (the pair trigger), unchanged. Two wider forms were measured on the three-face family and set aside (below). The commit that tried one (`e8f4d0b640`) is superseded by `a2d3b83f0f`, which restores the pair trigger.
- **`point_at`'s range is a test in the code** (delta-fix 5).
  - The rectangle and walked lanes lay no side wider than a quarter turn (`sizing::MAX_ANGULAR_STEP` caps every chord and lattice step). The trimmed lane's triangulation is bounded by its certificate and fold reads, not by a width.
  - So a side whose regular ends are half a turn or more apart in `u` (on a torus, also in `v`) keeps the chart midpoint.
  - So does a torus side whose foot is a quarter turn or more round the tube from either end: its midpoint has crossed the tube's centre circle and the foot is on the far side.
  - The old foot row's torus case, 2 rad wide in `u`, was such a side. Its foot sat 0.87 from the point it stood for, on the tube's far side, and the row accepted it. It is now `join::tests::a_side_past_its_range_keeps_the_chart_midpoint`'s.
- **A piece's corners travel whole** (delta-fix 3).
  - The certificate reads a piece's corners as a set: a cylinder's or sphere's its points; a cone's each chart point with its own singular flag (every side once, and the orientation term's absolute value); a torus's or spline's their chart box. So the one order a piece has is its winding, which is the fold read's.
  - Each corner is now one value (`join::Corner`: mesh id, chart point, singular flag; `join::Piece` for `held`). A chart point cannot be handed over with another corner's flag, and two corners swapped whole are a piece wound against its face.
  - Under that mutant, 14 `mesh` rows red, every row through `split` among them.
- **A side used past twice by one face refuses `Triangulation`** (delta-fix 8).
  - The census counts id pairs, and one id pair can be two chart edges where both ends have two chart copies (a seam's). A triangulation that lays a side between two seam points' far copies uses that pair past twice, with no fold of its own.
  - Nothing shows a valid body cannot reach that. So the face refuses, typed, at its own turn in arena order, instead of reaching `tessellate::joined`'s panic, which is left for a lane's or the join's own bug.
  - Unreached in everything run here.

## The merge of main (`c60dadad36`), and the delta pass on top

Main merged as one merge commit at `985009a7b7`. Conflicts, each resolved by meaning:
- `.config/nextest.toml`: main's side, with this PR's four renamed `reach_probes` rows re-applied to its slow-set lines.
- `crates/mesh/src/trimmed_collapsed_rows.rs`: main's digests taken at the merge, then re-taken here (below).
- `crates/mesh/tests/reach_probes.rs`: main's needle-funnel and quarter-turn rows, with this PR's renamed cone-sliver row's header re-applied.
- `work/tesslane`'s needle-funnel and tilted-circle items: both dated sections kept.
- After the merge: `geom::Radius` on cylinder and sphere radii, and `face_surface`'s `Result`, in this PR's rows (`65b3569ea2`).

**Head's reds on the merged tree, sorted** (`mesh` whole, each with its control):

| row | class | what |
|---|---|---|
| `join::tests::every_lane_reads_the_pieces_of_its_split` | (b) | since a closed ball keeps its own chart (PR 7602), the trimmed sphere arm has no inside side with two shared ends at δ 0.3; the sphere's case takes δ 1 |
| `split_rulings::a_shell_thinner_than_delta_meshes_split_or_unsplit` | (b) | main's `finished` now refuses a split seam's vertex as joinable at rest (`JoinableVertexAtRest`); the split bodies take the volume of the body as built, which a split edge and a rigid pose leave |
| `trimmed::collapsed_rows::the_class_meshes_to_one_digest_at_every_eps` | (b) | main's pins on lofts this PR re-meshes; red with the split off too; re-taken, the same at three ε; main's pass on `origin/main` (base run) |
| `reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice` | (b) | main's 1226 above; here 1214, with the split on and off alike (the lane's shared-side insert retired; the join splits nothing there); main's passes on `origin/main` |
| `route_rows::a_body_that_meshes_records_mains_k_stream` | (b) | the ball less a slab turned 0.3: main's trimmed lane put one point on its sphere by the shared-side insert (4204 positions; with that insert switched off, main refuses the face `FoldedTriangle`); here 4203. The same bytes with the split off and with the chart midpoint, so neither the join nor the foot moved it, and the join splits nothing on it; its K stream is main's. Main's pin passes on `origin/main` |

No (c).

**The second merge of main** (`cd36a9bf2c`, main at `080fefddfe`, after the outage):
- One conflict, `crates/mesh/src/planar.rs`: main's sliver flip of the planar patch's triangles, kept with this PR's empty split notes.
- After it, this PR's rows read main's `geom::RingTorus`, `geom::SpindleSheet` and `geom::HalfAngle` (`9960d74807`).
- The pins re-taken on it (`a2d3b83f0f`), each the same at three ε, with main's passing on `origin/main`: the quarter-turn funnel (1214) and one collapsed-loft digest. The walked bores, the band and the 0.04 digest hold their pair-trigger pins.
- `mesh` whole with the slow set: 585/585 at ε 10⁻⁹ and 10⁻⁶. At 10⁻¹², three rows red that are red on `origin/main` alone at 10⁻¹² too, so main's:
  - `d9_mesh_goldens`' two rows: a fillet refusing `DescriptionUncertified` before anything meshes.
  - `perf1_torus_sizing::torus_sizing_sweep_is_sound_tight_and_on_the_ideal`: a pin to stop at the kernel limit, which now passes.
- `degree1_loft_slabs::an_interior_arc_refined_by_its_neighbours_lofts` (all three δ): passes on the merged tree and on `origin/main` alone.

**The memo key and a lone-vertex ring** (delta-major-1).
- Finding: the key skipped every `LoopBoundary::Empty` loop, so a plane face holding a lone-vertex ring had its ring-free twin's key. After the twin, `tessellate_with` served the ringed face where `tessellate` refuses `EmptyLoop` (the planar lane walks every loop).
- Cure: `memo::FaceInputs::gather` folds such a loop as a loop with no edges, at its slot in face order.
  - No cycle has no edges, so the marker names that loop's kind and nothing else.
  - Its vertex is not folded, because no lane reads more of a ring than that it is there.
- Each door answers the lane's own answer: the wall meshes, and a plane face refuses `EmptyLoop`, through both doors, fresh and after its twin.
- No rectangle-lane face can hold a ring: the router sends every ringed curved face to the trimmed lane (`tessellate::route_of`).
- Row: `lift_probes::a_lone_ring_answers_alike_through_both_doors` (the top cap and the wall; plain, memo fresh, twin first then ringed, ringed first then twin; δ 0.1 and 0.01). Red when the key skips the ring: the twin's entry answers the ringed cap.
- The class, checked. The key's other defaults are:
  - the lineage on a cycling split record: `None`, as `topo::props`' flattening stamps it, which the curved lane reads;
  - a half-edge's image where the domain lift holds no row: the trimmed lane reads the lift's rows alone;
  - the surface's fields and sense on the planar lane, which takes its frame from the chord points (`planar.rs`' module doc).

## The three-face family (delta-major-2): measured, ruled, filed

The reviewer found a family the pair trigger reaches only in part: caps of the ball less a box, met with a half space, that also meet the box's face. One corner on the box's arc takes a sphere patch of rim points out of the trigger's reach, and the cap meshes positive but nearly flat. On `c58b8f5294`, 113 of 2,048 cells were under half the merge-base's volume, down to 0.014 of the body's.

Two wider forms of the census were measured against it, and two narrower forms of the wider one. Taken on the merge of today's main (1,968 cells of 246 bodies, δ 10⁹ to 10⁻³, against main's own mesh at δ 10⁻³; H1 and H2 on the first merge):

| | < 0.02 of the body's | < 0.05 | < 0.10 | < 0.25 | < ½ main | least / body | overhead over `mesh` / `sweep`'s meshing modules |
|---|---|---|---|---|---|---|---|
| main | 0 | 0 | 0 | 21 | – | 0.197 | – |
| the split off | 3 | 21 | 28 | 149 | 145 | 0.014 | – |
| **the pair trigger (this PR)** | 3 | 20 | 26 | 138 | 133 | 0.014 | +0.01 % / +4.94 % (+0.026 % without one module; below) |
| H1: a side both of whose ends the face shares with one face, on every face | 0 | 0 | 0 | 21 | 34 | 0.197 | +4.1 % (planes +160 %) / not run |
| H2: H1, mutual | = the pair trigger | | | | | | |
| V2: H1 on curved faces, in place of the trigger | 0 | 0 | 0 | 21 | 34 | 0.197 | +0.01 % / +7.02 % |
| V3: V2 on triangles laying no point of the face's own | = V2 | | | | | | +0.02 % / +7.07 % |

None refused, flat, non-positive or failing `check_mesh`, in any form.
- H1 split every plane's diagonals whose ends lie on one curved neighbour. It gained no volume (a plane piece lies in its triangle), reddened eleven rows, and flipped the whole frustum at δ 2·10⁻⁸ to `UnresolvedWinding`.
- V2 and V3 failed the overhead condition (about 1 %) on `sweep` for one reason. Main's trimmed sphere arm and rowless cylinder arm lay whole patches on their boundary points, with no thin region: `spheres_crossing_off_every_edge` +22 % of that module, `bisector_nodes` +5.5 %, +0.26 % without the first. So "every corner is a shared point" does not tell a thin cap from a patch laid on its rim. The pair trigger tells them apart by asking the same of the face across, which a third face's corner defeats.
- **Ruled**: the pair trigger as reviewed stays, and no fourth form is built here.
  - `tessellate` owes distance and a closed manifold, not volume (`crates/mesh/README.md`, PR 7592).
  - The family is filed as a P2 row, `work/tesslane/a-thin-cap-clipped-by-a-third-face-meshes-nearly-flat.md`, with every table, the trace of the seven cells the trigger reaches in part, what main's retired in-lane rule did there, and what a cure would have to tell apart.
- The cap row's three-face cell asserts what is owed: it meshes, closed, with positive volume (0.238 of the body's).

## Relations and the rows that pin them (changed rows)

| Relation | Row | Red when |
|---|---|---|
| A natural body's split reads every piece it makes | `join::tests::a_natural_body_holds_every_piece_its_split_makes` (a cap of the unit ball, height 0.03, at δ 10⁹, 1 and 0.3: pieces made = pieces held) | pieces unread. No natural body reaches a refusal from the fold read on a piece (searched with that read off for pieces: the `mesh` suite, the class, the family; `sweep` not searched); measured, said at the row |
| A side past `point_at`'s range keeps the chart midpoint | `join::tests::a_side_past_its_range_keeps_the_chart_midpoint` (a sphere side 3.2 rad wide; torus sides 3 and 2 rad wide in `u`; a torus side within range takes its foot) | the range test off |
| A cap thinner than δ encloses its volume | `sweep`'s `snowman::a_cap_thinner_than_delta_encloses_its_volume`: the 30 cells as before (measured 0.663 to 0.917 at three ε); the foot's three witnesses meshing, closed, within the row's band (measured 0.582 to 0.658; no longer pinned to a fit); the three-face cell the trigger does not reach meshing, closed, with positive volume | the pair trigger off (the cap at −60° goes flat); the chart midpoint (`FoldedTriangle` on the first witness) |
| The pieces carry their corners whole, and each face's pieces are read on its own row | every row through `split`; `join::tests::every_lane_reads_the_pieces_of_its_split`'s bored ball at δ 0.02 (its bore's pieces, read on the ball's row, are inside it by 0.046) | two corners swapped: 14 rows; the pieces read on another face's row: that row (`CertificateExceeded`) |

## Measured, and what the measurements did not cover (changed)

- **The three-face family**: above, and filed.
- **The foot outside the face's region** (delta-fix 6). Nothing places the foot inside the region: a piece that leaves it is caught only if it folds or leaves the certificate, said at `point_at`. Searched for a body where it leaves (2,616 cells of the three-face family, δ 10⁹ to 0.01: every mesh point inside the body's region); none found in the time box.
- **The split's scan** (delta-fix 9): one scan of the patch per side, and `cut` another. On the crossing rods at δ 0.1, the census and the split take 1.1 % of the meshing call (an unoptimized build, 512 triangles). Not indexed; the number is at the site, marked measured.
- **`sym11`'s `r2_link`** (delta-fix 16): frozen 668 against its ceiling of 656, on `origin/main` at `985009a7b7` and on this head alike. Main's red; this PR does not move it.

## What the pair trigger costs

How it is counted:
- A per-call digest of every `tessellate` call (each face's triangle count and placed corners), `CAD_FUZZ_SEED=1`, ε default, each test's own δ.
- The merged tree (`080fefddfe`) with the trigger, against the same tree with it off.
- nextest's 5-minute cap stops the same rows on both sides (`quadric_pair_sections`' four rows and the crossing rods, in a debug build), so they are counted on neither.

Results:
- `mesh` whole: +0.01 % of triangles; 0 outcome flips; 13 rows move.
- `sweep`'s meshing modules: **+4.94 %** (414,888 of 8,399,380); 0 outcome flips; 6 rows move. **Without `spheres_crossing_off_every_edge`: +0.026 %.**
- The six rows, every one a body with two faces within δ:

| row | triangles | volume, trigger off → on (of the body's) |
|---|---|---|
| `spheres_crossing_off_every_edge::a_circle_beside_a_pole_builds_though_the_mesher_refuses_it` | +243,884 | 0.802 → 0.807 (the 10⁻⁵ circle) and 0.804 → 0.807 (the 10⁻³ ball) |
| `spheres_crossing_off_every_edge::a_trimmed_face_cut_beside_its_pole_builds` | +169,500 | 0.803 → 0.807 |
| `bisector_nodes::slanted_bores_build_every_operation_one_difference_pinched_to_itself` | +1,224 | 25.10446 → 25.10440 and 18.22871 → 18.22863 (no closed form read by the row) |
| `snowman::a_cut_ends_at_the_nearest_of_several_boundary_hits` | +228 | flat (−7·10⁻²⁰) → 2.1·10⁻⁶ |
| `spheres_crossing_off_every_edge::a_ball_near_tangency_builds_at_the_default_band` | +32 | 0.406 → 0.51 to 0.69 |
| `snowman::a_cap_thinner_than_delta_encloses_its_volume` | +20 | flat or negative → 0.66 to 0.69 |

- **Where the trigger buys nothing.** On the three lens rows and the slanted bores, the mesh with the trigger off is already positive near the body's volume (0.80, and unchanged on the bores). There the trigger's triangles are triangles for nothing.
  - On the lens rows that is 16,001 and 31,430 chord points on one small circle beside a pole, which main's sphere arm lays (`work/tesslane/a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm.md`, evidence added).
  - Main's own lens faces are 47,994 and 94,281 triangles, more than this head's with the trigger on.
- Where the trigger-off mesh is flat (the snowman caps) or under half (the near-tangency lenses), the trigger cures it.
- The condition was "under about 1 %". On `mesh` it is met; on `sweep` its letter is exceeded, at +4.94 %. The orchestrator read the condition on its purpose (the trigger reaches its own class and nothing else: no flip, no red, six rows, each two faces within δ), with the two facts above as the grounds. The earlier "+0.002 % over `sweep`" was the pre-merge tree's.

## What moved, against `origin/main` `080fefddfe` (replaces the merge-base list)

Same digest, `origin/main` against this head, with renamed rows paired by their old names.

**`mesh`**: 13,874 calls; 13,677 identical; 27 outcome flips. Every flip is main refusing where this head meshes, none the other way: `OverusedSide` on the bored ball, `EmptyLoop` on the lone ring, `FoldedTriangle` on the ringed near-pole tube.

| row | calls | triangles |
|---|---|---|
| `reach_probes::a_cone_sliver_between_two_plane_faces_meshes_manifold` | 24 | +436 |
| `reach_probes::a_rod_sliver_between_two_plane_faces_meshes_manifold` | 2 | +560 |
| `reach_probes::crossing_rods_mesh_manifold` | 4 (the rest stopped by the cap) | −632 |
| `reach_probes::a_ball_less_a_half_space_under_its_pole_meshes_manifold` | 1 | +8 |
| `reach_probes::a_ringless_cone_face_near_its_apex_meshes_sound` | 2 | +36 |
| `reach_probes::a_needle_funnel_cut_at_its_apex_meshes_at_every_delta` | 10 | +664 |
| `reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice` | 2 | −24 |
| `split_rulings::a_walked_face_whose_neighbour_holds_both_rims_shares_no_edge` | 32 | −436 |
| `split_rulings::no_walked_triangle_has_an_edge_a_neighbour_makes` | 12 | −88 |
| `route_rows::a_split_side_body_records_the_walks_decisions` | 2 | −172 |
| `route_rows::a_body_that_meshes_records_mains_k_stream` | 4 | −8 |
| `faces_that_bound_no_region::a_lens_of_two_short_arcs_meshes_at_a_coarse_delta` | 2 | −8 |
| `trimmed::collapsed_rows` (four rows) | 48 | −380 |
| `d9_mesh_goldens` (both rows) | 12 | −90 |

The review's three numbers (against `401ffb83b5d3`, the unit alone):
- the rod sliver: +560 (this list +560; the earlier body's +3,676 was wrong);
- the crossing rods: −1,288 (−632 here, over the calls that ran inside the cap);
- `bisector_nodes`' cylinder faces: −19,500 over 11 rows here (below).

**`sweep`'s meshing modules**: 3,805 calls; 3,602 identical; 0 outcome flips.

| row | calls | triangles |
|---|---|---|
| `bisector_nodes`, 11 rows (the rod against a bore, the seams from twice the root band and oblique, the edge near a node, equal cylinders with meeting axes, slanted bores, the family re-posed, the pipe cross, the tee and capped cross, two crossing bores, the rim through the nodes) | 82 | −19,500 (trimmed cylinder faces lose the points main's shared-side insert laid; the join splits only on the slanted bores) |
| `spheres_crossing_off_every_edge`, 5 rows | 105 | −175,532 (main's in-lane insert on the near-pole lens faces) |
| `snowman::a_cut_ends_at_the_nearest_of_several_boundary_hits` | 10 | +100 (the snowman's cap: the join's splits against main's insert) |
| `tilted_sphere_pair`, 2 rows | 6 | +178 |

**How the overhead and the moved lists are counted** (fix-list 12): per call and per triangle, at each test's own δ, over `mesh` whole and over the 131 `sweep` modules whose source names `mesh::` (64 reach `tessellate` in a run).

**The unpaired `sweep` keys** (fix-list 13): two runs of one tree paired every key. Between trees, only renamed rows and the calls a cap stopped differ.
