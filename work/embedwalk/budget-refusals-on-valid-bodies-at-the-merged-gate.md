---
id: budget-refusals-on-valid-bodies-at-the-merged-gate
kind: issue
title: Valid bodies that ran out of the gate's depth or pair budget on main with no other row carrying the cause; after the 2026-12-14 re-measure none is left (the last three certify their pairs, and the needle now refuses on EMBEDCORNER's short curved shared edge)
status: closed
opened: 2026-12-06
priority: P1
cost: M
pr: 9353
closed: 2026-12-14
---

## Finding

Measured on `embedgate/gate` (main merged 2026-12-06) by the census in `the-at-rest-gate-certifies-embedding`'s `## Measured (lane C, 2026-12-06)`, harness `embedgate/gate-measure`.

With the gate on, the walk runs out of its depth or pair budget
(`GATE_BUDGETS`: depth 40, 65,536 pairs) on these valid bodies.

| budget | faces' kinds | tests | cheapest test |
|---|---|---:|---|
| depth | Plane/Plane | 14 | `topo::all` `the_fin_crown_winds_as_a_solid::every_union_of_the_fin_crown_with_its_probes_winds_as_a_solid` |
| depth | Plane/Cylinder | 4 | `step-import` `build::tests::the_folded_lid_imports_whole_where_the_file_tells_its_lids_apart` |
| depth | Cylinder/Cylinder, Plane/Cone, Cone/Cone, Sphere/Plane | 8 | `a_closed_conic_in_the_partners_face::ellipse_rims_tangent_outside_build_every_op` |
| pairs | Plane/Cylinder | 4 | `a_closed_conic_in_the_partners_face::a_boss_inside_a_hole_sharing_a_vertex_beside_the_tip` |
| pairs | Plane/Plane | 2 | `a_doubled_line_does_not_revert::bricks_a_hair_apart_on_one_line_escalate_with_the_move_that_builds` |
| pairs | Cone/Plane, Torus/Torus, Sphere/Sphere | 3 | `band_mixed_corner_reach::the_bracket_builds_at_the_witness_sizes_and_up_to_its_real_limit` |

That is 35 tests, about 45 workspace-wide. Plus 2 tour asks
(Nurbs/Nurbs, pairs, 33 s each). The planar depth rows are the
cheapest to trace. Faces that share nothing and sit within a fraction of
a millimetre were the shape on 22 Nov
(`embedwalk/share-nothing-face-pairs-are-halved-over-their-carriers-crossing-off-the-faces`);
whether these are the same shape is not traced.

## Measured (Plane/Plane depth, 2026-12-07)

PR 8707. On main the gate is not asked, so the rows were reproduced by
a probe-only hook asking `clearance::embedded` over each finished
solid's plane faces at depth 40 and 65,536 pairs (probe runs in the
PR's body).

- **Cause, demonstrated on the fin crown:** two plane faces that share
  nothing, a corner of each 7e-7 m from the other face's corner. A cell
  holding a corner holds its carrier past the corner, the two carriers
  cross there, and no cell the depth budget reaches parts them. The
  distance path read each cell's carrier rectangle where E7 asks about
  the face's part of it. It is not the 22 Nov shape (a cell holding no
  point of its face).
- **Fixed:** the injectivity question reads a plane face's part of its
  cell (`clearance::parted_on_faces`). Fourteen tests leave the
  plane-face census's refusals: eight in `topo` with its slow set, five
  in `sweep`, one in `editor-core`; the fin crown's unions among them.
- **Still refusing, other shapes:**
  - faces that share nothing and touch within the band
    (`holes_meeting_at_a_vertex` ×5, `three_solids_on_one_line` ×2,
    `a_vertex_read_again_classes_every_edge::every_edge_…`): ties for
    the gate's point-key and record units;
  - faces sharing a vertex or an edge that graze there: filed with
    measurements in
    `a-grazing-planes-bodies-run-the-distance-walk-to-the-depth-floor`;
  - the pair count: this row's pairs rows, not traced.

Plane/Cylinder and the curved rows are not measured here: the reading
covers plane faces only
(`the-box-test-and-curved-faces-read-a-cells-carrier-where-its-faces-part-is-asked`).

## Measured (2026-12-09)

**Harness.** The gate is not asked on main: it lives on `embedgate/gate`, which has not taken main since 2026-12-06. So the gate's ask was carried onto main
`47fbdfc848` as a log-and-pass hook in `AtRestBody::validate`, on
`embedwalk/budget-remeasure-instrument` (MEASUREMENT ONLY, not for
merge). The hook asks each solid of each finished body
`clearance::embedded` at the gate's budgets (depth 40, 65,536 pairs),
and logs one row per ask with its verdict, the named faces' kinds, and
the solid's point keys held by two or more vertices. Bodies holding a
contact record are not asked, since the gate refuses them
`SelfContactUnread` before asking. This is a different instrument from
`embedgate/gate-measure`, which is that branch's 12-06 hook, and from
`embedwalk/split-ground-instrument-2`, which records every split but
only over its 21-test population. Two things it cannot see:
`embedgate/gate`'s point-key and record tie readings, which are not on
main, and `⊔`'s `validate_assembled`.

**Runs** (hosted `probe.yml`, CI's build, slow sets included, each test
capped at 360 s):

- census: `topo` 48496677279; `mesh` 48496683604; `editor-core`,
  `step-import`, `viewer` and `step-export` 48496690810; `sweep` whole,
  in four shards by the test's first letter (48496701885, 48496708280,
  48501827904, 48501855807); the tour's `projectbox` tests 48496956436;
- refusing pairs traced (shared edges, shared vertices, vertex points):
  48503291236, 48505577672, 48506190504, 48510741797, 48516931687.

`sweep` was run whole, not sampled.

**Then and now.** On 2026-12-06: about 35 tests observed, about 45
workspace-wide (gate on, `sweep::all` sampled 1 in 10, a 900 s cap), plus
2 tour asks. On 2026-12-09, counting the tests whose first non-embedded
ask is a `Budget` refusal (what the gate on would stop at):

| package | depth | pairs |
|---|---:|---:|
| `topo` | 9 (5 at point-key ties) | 2 |
| `mesh` | 1 | 2 |
| `editor-core`, `step-import` | 3 | 2 |
| `sweep` (all 4,386 tests) | 38 (3 at point-key ties) | 22 |
| tour `projectbox` | 0 | 2 |
| **all** | **51** | **28** |

That is 79 tests. 128 tests hold at least one budget-refusing ask anywhere,
and those are the population routed below. The count is not comparable
to the 12-06 one as a trend, for three reasons:

- `sweep` is counted whole here;
- every ask is logged and passed, where the gate stops at the first;
- the fixes since 12-06 (8703, 8707, 8722, 8782, and EMBED's and
  EMBEDCHART's departure work) turned refusals that came first in a test,
  such as departure refusals, into asks that now run on to the budget.

Every row the 12-06 table names was rerun. The fin crown's unions now
certify (PR 8707). `the_folded_lid…`,
`a_boss_inside_a_hole_sharing_a_vertex_beside_the_tip`,
`bricks_a_hair_apart…` and the tour spring still refuse. The
`ellipse_rims_tangent_outside…` and `the_bracket_builds_at_the_witness_sizes…`
rows no longer refuse on a budget.

**Where each class now lives.** The tests routed to each row are listed
on that row under a dated `## Measured on main` section.

| class (shape of the refusing pair) | tests | row |
|---|---:|---|
| a solid with two vertices on one point key (point-key ties main does not read) | 8 | `embedgate/the-embedding-question-reads-two-vertices-on-one-point-key-as-one` |
| cylinders beside a lens or rim-star node | 17 | `embedwalk/the-distance-walk-runs-to-its-floor-beside-a-lens-node` |
| faces meeting at an edge or vertex and approaching tangentially beside it | 21 | `embedwalk/a-grazing-planes-bodies-run-the-distance-walk-to-the-depth-floor` |
| a plane and a cone at or beside the apex | 10 | `embedcone/the-apex-census-rows-that-still-refuse-read-cells-short-of-or-off-the-apex` |
| the needle and unit funnels (`mesh`) | 2 | `embedcone/a-needle-funnel-cut-at-its-apex-runs-out-of-pairs-…` |
| the revolved notch, f64 and Interval | 2 | `embed/a-mirrored-revolved-notch-spends-the-pair-budget-…` |
| faces sharing nothing whose nearest vertices stand 4e-9 to 3e-7 m apart | 7 | `embed/two-faces-sharing-nothing-52-bands-apart-…` |
| hollowed cone bodies, Plane/Cone | 6 | `embedgate/the-f64-cavity-gate-refuses-thirty-two-valid-shells` |
| the tour's six-turn spring, one NURBS wall against itself | 2 | `embedwalk/the-projectbox-springs-coiled-wall-spends-the-pair-budget-against-itself` (new) |
| residue, below | 53 | this row |

The routing is by test family and by the refusing pair's shape: whether
the two faces share an edge or vertices, and how far apart their nearest
vertices are. No pair was traced cell by cell. A test can therefore sit
on a row whose cause does not explain every one of its refusing asks.

**Residue: what no other row carries.** 3 tests after the 2026-12-11
trace (20 after the 2026-12-10 trace, 53 on 2026-12-09). The 2026-12-10
residue, grouped by the refusing pair's shape; `## Traced (2026-12-11, …)`
routes every group but the last:

- Plane/Cylinder pairs sharing two edges and four vertices at a closed conic's tip, nearest vertices 2e-7 to 6e-6 m apart (`Budget(Pairs)`) (4):
  - `sweep` `a_closed_conic_in_the_partners_face::a_boss_inside_a_hole_sharing_a_vertex_beside_the_tip`: Pairs Cylinder/Plane; Pairs Plane/Cylinder
  - `sweep` `a_closed_conic_in_the_partners_face::review3_a_meeting_off_the_carrier_says_so`: Pairs Plane/Cylinder
  - `sweep` `a_closed_conic_in_the_partners_face::short_arcs_at_a_crescents_tip`: Pairs Cylinder/Plane; Pairs Plane/Cylinder
  - `sweep` `a_closed_conic_in_the_partners_face::short_arcs_at_a_turned_tip_at_the_finest_band`: Pairs Cylinder/Plane; Pairs Plane/Cylinder
- Bodies built at `Sym<Interval>` over a document box, whose vertices are enclosures up to 0.09 m wide (`Budget(Pairs)`, Plane/Plane sharing an edge) (2):
  - `others` `a_taken_slab_over_a_box_is_never_refused_as_a_flip::a_slab_under_a_taker_over_wider_boxes_is_never_refused_as_a_flip`: Pairs Plane/Plane
  - `others` `witness_premises_rows::a_flip_on_a_body_with_a_round_hole_is_refused_named`: Pairs Plane/Plane
- NURBS walls: a collapsed side's twin strut (`mesh`) and a tilted circle elbow at the loft door; faces share four vertices (`Budget(Pairs)`) (2):
  - `mesh` `trimmed::collapsed_rows::a_collapsed_side_is_walked_as_its_unpinned_twins_strut_is_chorded`: Pairs Nurbs/Nurbs
  - `sweep` `pinned_corners_at_the_loft_door::a_tilted_circle_elbow_just_clear_of_its_tangent_builds_unless_its_wall_turns`: Pairs Nurbs/Nurbs
- Torus and sphere pairs (`Budget(Pairs)`): thin tube walls, the plane under a donut's tube, sphere seam regions (6):
  - `sweep` `germ_plane_torus_frame::a_band_pose_under_the_tubes_top_reaches_the_donuts_door`: Pairs Plane/Torus; Pairs Torus/Plane
  - `sweep` `the_door_reads_seam_regions_as_tier_3_does::a_corrupt_body_does_not_finish_and_the_raw_door_panics_only_where_it_did`: Pairs Sphere/Sphere
  - `sweep` `the_door_reads_seam_regions_as_tier_3_does::an_over_cover_whose_region_encodes_its_side_is_refused_by_the_census`: Pairs Sphere/Sphere
  - `sweep` `verbs_tubewall_r2_probes::r2_the_bore_has_a_nonempty_escalating_zone`: Pairs Torus/Torus
  - `sweep` `verbs_tubewall_r2_probes::r2_the_thinnest_accepted_wall_still_validates`: Pairs Torus/Torus
  - `sweep` `verbs_tubewall_r2_probes::r2_the_wall_has_a_nonempty_escalating_zone`: Pairs Torus/Torus
- Spheres within the band of a slab or of each other (`Budget(Depth)`) (3):
  - `sweep` `offer_rows::ball_under_a_slab_in_band_subtract`: Depth Plane/Sphere
  - `sweep` `offer_rows::nested_off_axis_in_band_subtract`: Depth Sphere/Sphere
  - `sweep` `offer_rows::nested_off_axis_in_the_zero_band_subtract`: Depth Sphere/Sphere
- Faces sharing nothing whose distance lower bound is at zero or in the band at the depth floor; whether they touch was not determined (3, traced 2026-12-10, below):
  - `sweep` `band_turn_overrun_fillet::a_fillet_turn_builds_at_the_chamfers_band_and_escalates_in_its_own`: Depth Plane/Cylinder
  - `sweep` `band_turn_overrun_fillet::the_needle_builds_then_refuses_at_the_turn_as_it_flattens`: Depth Cylinder/Plane
  - `sweep` `snowman::a_cut_ends_at_the_nearest_of_several_boundary_hits`: Depth Plane/Plane

**Not measured.** 67 tests ran out of the 360 s cap inside an ask, so
their verdict is unknown. By family: `cylinder_sphere_frame` 7, `spline_section_trims` 6, `quadric_pair_sections` 5, `a_closed_conic_in_the_partners_face` 4, `verbs_cylsph_opening` 4, `reach_probes` 3, `spheres_crossing_off_every_edge` 3, `a_cone_with_a_ball_or_a_cone_in_every_order` 2, `a_partner_across_a_lofted_wall_is_joined_on_its_section_value` 2, `an_aimed_ray_from_far_reads_a_split_side_right` 2, `bisector_nodes` 2, `germ_plane_torus_chord` 2, `germ_plane_torus_frame` 2, `germ_plane_torus_spiric` 2, `germ_sphere_no_crossings` 2, `review_d2_adv_probes` 2, `lift_probes` 1, `e6_split_reads_interval` 1, `periodic_loop_edge` 1, `a_rigid_turn_keeps_a_slivers_volume` 1, `a_ringed_wall_divided_by_a_carried_chord` 1, `a_vertex_on_a_grazing_plane` 1, `cell_region_bodies` 1, `ellipse_torus` 1, `germ_sphere_torus_placements` 1, `germ_tilted_rod` 1, `germ_torus_components` 1, `germ_torus_rods` 1, `reach_split_gate_azimuth` 1, `section_end_poses` 1, `the_door_reads_seam_regions_as_tier_3_does` 1, `torus_doors_join` 1, `verbs_germarms2` 1. They are mostly sphere,
torus and cylinder-against-sphere bodies, which fits EMBED's
`a-sphere-against-a-torus-read-by-two-curves-splits-to-the-depth-floor-with-no-separator-margin-undecided`
(asks of 1,250 to 3,515 s). That is not verified here. Also not
measured: `demos/wild` and the tour outside `projectbox`; `⊔`'s
`validate_assembled`; and bodies holding records.

## Traced (2026-12-10)

The 2026-12-09 residue's two largest groups were traced pair by pair:
the blend and band bodies (24) and the plane and plane–cylinder pairs
(16). Four tests were listed in both the blend group and a sphere or
torus group; they stay in the sphere and torus groups, untraced.

**Harness.** `embedwalk/residue-trace-probe` and `-probe-topo`, MEASUREMENT
ONLY. They put the gate's log-and-pass ask
(`embedwalk/budget-remeasure-instrument`) on main `e4ad0b1383`, with three
traces:
- `embedwalk/spring-pairs-probe`'s per-pair trace;
- `embedwalk/sector-trace`'s split reasons, carried into it;
- for each refused pair: both cell regions, what `parted_on_faces` read,
  the shared set and both cells' `Local`, and the two carriers sampled
  9 × 9 over the cells, with their nearest approach and the angle between
  their normals.

**Runs** (hosted `probe.yml`, slow set included): sweep 48535357489,
48540071534, 48543410160, 48545622206; topo 48535366431, 48538232207,
48542494378.

Each cause's row carries a dated section with the refused pairs:

| cause | row | traced | by family |
|---|---|---|---|
| `present_plane` reads no strip middle (two line edges with no common end), so a thin face is halved along its length to the pair budget | new, EMBEDCORNER `a-strip-middle-is-read-by-no-presentation-so-two-thin-faces-along-one-edge-spend-the-pair-budget` | `generic_corner_six_runs`, `tool_on_a_block_corner_tilted_at_its_arm`, `worst_admitted_obliquity_on_a_tight_rim_is_the_faces_corner` | `print_the_arm_at_a_small_k`, `print_rk_probe` |
| plane faces at a corner, carriers crossing past the shared cell: one side's part read whole or non-empty off its face | new, here, `plane-faces-meeting-at-a-corner-across-crossing-carriers-are-not-parted-on-their-faces-beside-the-shared-cell` | `a_box_along_the_junction_at_rest`, `a_box_along_the_junction_turned`, `a_box_along_an_inflection_ruling`, `unions_through_ring_vertices_and_like_far_ends_build_sound`, `review_tilted`, `a_partner_tipped_off_the_face_builds_sound_or_refuses_typed_at_every_pose` | — |
| a curved face's cell read as its whole carrier cell beside crossing carriers | here, `the-box-test-and-curved-faces-read-a-cells-carrier-where-its-faces-part-is-asked` | `review_curved`, `review_6020_seam_poses`, `a_boolean_through_a_strut_vertex_…`, `the_sweep_builds_every_convex_overrun_…` (fillet), the two `…_at_interval` chain rows, `a_vertex_on_a_curved_face_is_confirmed_by_its_trim` | — |
| faces leaving a shared edge along nearly one plane (within about 1° of flat or folded back) | here, `a-grazing-planes-bodies-run-the-distance-walk-to-the-depth-floor` | the two f64 chain rows, `a_sharp_plate_offset_…`, `a_section_end_at_the_band_edge_…`, `the_mixed_corner_recourse_…`, both cap ring rows, `wedge_tilted_into_a_block_subtract` | — |
| a plane tangent to a cylinder across their shared edge, both presented, no separator signs | EMBEDSMOOTH `no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth` | `d2_no_input_reaches_a_panic`, `d2_reached_variants`, `r2_no_sliver_wedge_pose_…` | — |
| an unrecorded vertex-on-edge touch at (1.5, 1.0, 1.7) | HELDRECORDS `a-fold-of-prisms-on-one-contact-line-leaves-a-vertex-on-edge-unrecorded-in-its-union` | `a_prism_moved_off_the_line_…` | — |
| a point key under two vertices | EMBEDGATE `the-embedding-question-reads-two-vertices-on-one-point-key-as-one` | `the_plate_against_the_holes_union_…` | — |
| faces sharing nothing that touch in the band | EMBEDGATE `the-gate-has-no-tie-reading-for-a-vertex-on-a-face-inside-a-solid` | `every_edge_a_vertex_read_again_…` (the kind of touch not read) | — |
| a slit: two planes back to back 7e-9 apart | EMBEDGATE `a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate` | `probe_the_dimple_lune_…` | — |

So 31 tests are traced and routed, 2 are routed by family, and 3 are
traced but stay here (the residue's last group). Every refusal traced
except the strip and the tangent seam is on the distance path. The
carriers' samples over the refused cells meet to well under a cell
there, so no depth parts the pair. The causes differ in why the reading
before the distance test did not decide the pair.

**Not verified.**
- Why `6v3`'s cell in the junction reads `Undecided` and a non-empty part
  although the samples put it 8e-3 off its face.
- Whether the three left here are touching faces.
- `review_6020_seam_poses` and the two `d2` rows timed out at 360 s with
  the trace on. Their first budget refusal was read; later
  asks were not.

## Traced (2026-12-11, the 2026-12-10 residue re-measured on main and traced)

**Harness.** `embedwalk/umbrella-trace-2-probe`, MEASUREMENT ONLY:
`embedwalk/residue-trace-probe`'s head `d4ea3792d4` (deleted, fetched by
SHA) merged with main `7a8a776386`, after PRs 8643, 8769, 8910, 8913
and 8939. `injective.rs` is main's, with each `Unpresented::Local`
re-marked by its line. The probe has:
- the gate's ask logged and passed;
- the per-pair trace: both cells' regions, what `parted_on_faces`
  read, the shared set and both `Local`s, and the carriers sampled 9 × 9
  over the refused cells, with their nearest approach and the normals'
  angle;
- each departure split's presentation states (`P-side`, `Local@<line>`,
  …) in a per-ask histogram;
- new here, the refused cells' carrier hulls' support gap along the
  walk's five directions and along the samples' nearest-points
  direction.

**Runs** (hosted `probe.yml`, `sweep editor-core mesh`, slow set,
default ε, each test capped at 360 s): 48704418242 (verdicts and
geometry) and 48707744177 (the same with the presentation states, and
`offer_rows::every_sphere_offer_passes_just_below_it`, whose `#[ignore]`d
children are the three `offer_rows` rows). Four tests time out at the
cap in both runs (the three `a_closed_conic_…` tip rows and
`germ_plane_torus_frame`), and the elbow times out in the second run.
Their asks up to the cap are read.

**The residue, re-measured.** The 2026-12-10 residue's six groups hold
20 tests, and each one was run:

| package | test | first non-embedded ask on main | now |
|---|---|---|---|
| `sweep` | `a_closed_conic_in_the_partners_face::a_boss_inside_a_hole_sharing_a_vertex_beside_the_tip` | `Budget(Pairs)` Plane `3v1` / Cylinder `4v1` | routed |
| `sweep` | `…::review3_a_meeting_off_the_carrier_says_so` | the same | routed |
| `sweep` | `…::short_arcs_at_a_crescents_tip` | the same | routed |
| `sweep` | `…::short_arcs_at_a_turned_tip_at_the_finest_band` | the same | routed |
| `editor-core` | `a_taken_slab_over_a_box_is_never_refused_as_a_flip::a_slab_under_a_taker_over_wider_boxes_is_never_refused_as_a_flip` | `Budget(Pairs)` Plane/Plane | routed (new row) |
| `editor-core` | `witness_premises_rows::a_flip_on_a_body_with_a_round_hole_is_refused_named` | `Budget(Pairs)` Plane/Plane | routed (new row) |
| `mesh` | `trimmed::collapsed_rows::a_collapsed_side_is_walked_as_its_unpinned_twins_strut_is_chorded` | `CollapsedChart` | off this row: carried by `embed/a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate` |
| `sweep` | `pinned_corners_at_the_loft_door::a_tilted_circle_elbow_just_clear_of_its_tangent_builds_unless_its_wall_turns` | `Crosses` at `9.4e-10`, Nurbs `6v1` against itself | routed (new row) |
| `sweep` | `germ_plane_torus_frame::a_band_pose_under_the_tubes_top_reaches_the_donuts_door` | `Budget(Depth)` Torus/Plane | routed |
| `sweep` | `the_door_reads_seam_regions_as_tier_3_does::a_corrupt_body_does_not_finish_and_the_raw_door_panics_only_where_it_did` | `Budget(Pairs)` Sphere/Sphere | routed (new row) |
| `sweep` | `…::an_over_cover_whose_region_encodes_its_side_is_refused_by_the_census` | the same | routed (new row) |
| `sweep` | `verbs_tubewall_r2_probes::r2_the_bore_has_a_nonempty_escalating_zone` | `Budget(Pairs)` Torus/Torus | routed (new row) |
| `sweep` | `…::r2_the_thinnest_accepted_wall_still_validates` | `Budget(Pairs)` Torus/Torus | routed |
| `sweep` | `…::r2_the_wall_has_a_nonempty_escalating_zone` | `Budget(Pairs)` Torus/Torus | routed |
| `sweep` | `offer_rows::ball_under_a_slab_in_band_subtract` | none: its 7 asks are `Embedded` (run 48707744177) | **passes**, dropped |
| `sweep` | `offer_rows::nested_off_axis_in_band_subtract` | `Budget(Depth)` Sphere/Sphere | routed |
| `sweep` | `offer_rows::nested_off_axis_in_the_zero_band_subtract` | `Budget(Depth)` Sphere/Sphere | routed |
| `sweep` | `band_turn_overrun_fillet::a_fillet_turn_builds_at_the_chamfers_band_and_escalates_in_its_own` | `Budget(Depth)` Plane/Cylinder | stays |
| `sweep` | `band_turn_overrun_fillet::the_needle_builds_then_refuses_at_the_turn_as_it_flattens` | `Budget(Depth)` Cylinder/Plane | stays |
| `sweep` | `snowman::a_cut_ends_at_the_nearest_of_several_boundary_hits` | `Budget(Depth)` Plane/Plane | stays |

One row passes on main, and the mesh row now meets `CollapsedChart`
first. Every other row still refuses on the same pair as on 2026-12-09.
The elbow now meets `Crosses` before its 10 `Budget(Pairs)` asks.

**Where each cause lives.** Each row carries a dated section with the
pairs, cells and numbers.

| cause | row | tests |
|---|---|---|
| a plane strip `6e-6` wide, tangent to its cylinder along a ruling and sharing both long edges, at `present_plane`'s `[e1, e2]` arm (`Local`), the cylinder `P-side`; 65,311 to 65,452 departure splits a pair | EMBEDCORNER `a-strip-middle-is-read-by-no-presentation-so-two-thin-faces-along-one-edge-spend-the-pair-budget` | the four `a_closed_conic_…` rows |
| coaxial tube walls or nested spheres a band or a few apart, sharing nothing: the cells sag past the gap, and the distance from the centre curve or centre reads it | EMBEDWALK `a-cylinder-cell-sags-past-a-gap-of-a-few-band-widths-at-the-depth-floor-where-its-radius-reads-the-gap` | `r2_the_thinnest_accepted_wall_still_validates`, `r2_the_wall_has_a_nonempty_escalating_zone`, both `nested_off_axis_…_subtract` |
| a torus cell read whole beside a plane's part across the thin cap strip the plane cuts off the tube's top | EMBEDWALK `curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented` | `a_band_pose_under_the_tubes_top_reaches_the_donuts_door` |
| two lunes of one sphere sharing meridians and a pole: the cells overlap on the one carrier, and no separator parts the presented sides | new, EMBEDWALK `two-lunes-of-one-balls-sphere-sharing-meridians-and-a-pole-spend-the-pair-budget` (P1) | both `the_door_reads_seam_regions_as_tier_3_does` rows |
| a torus bore of minor radius about `1.4e-8`, its halves across the tube both `P-side`, halved along the major circle | new, EMBEDWALK `a-torus-whose-minor-radius-is-a-band-or-two-spends-the-pair-budget-along-its-major-circle` (P1) | `r2_the_bore_has_a_nonempty_escalating_zone` |
| a loft wall pinched at an elbow: two chart points one short ruling apart read as a crossing under the band; `monotone` fails across the pinch | new, EMBEDWALK `a-loft-wall-pinched-to-a-few-hundred-eps-reads-crosses-against-itself-within-the-band` (P1) | `a_tilted_circle_elbow_just_clear_of_its_tangent_builds_unless_its_wall_turns` |
| plane corners of a body over a document box: `present_plane`'s corner-frame coordinates uncertified at an enclosure vertex | new, EMBED `a-body-over-a-document-box-spends-the-pair-budget-at-its-plane-corners` (P1) | both `editor-core` rows |
| a spline wall against itself at its collapsed side | EMBED `a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate` (section added) | the `mesh` row |

**The support-direction search.** No refused pair here is parted along
the samples' nearest-points direction where the five fixed directions
miss it: that direction reads `−1.1e-16` to `−0.15` on every refused
pair, or is undefined where the samples coincide (the lunes). So none is routed to
`the-support-test-reads-five-fixed-directions-and-misses-the-one-that-parts-a-curved-cell-from-its-partner`.
The direction is taken from carrier samples, not from the faces'
nearest points. On a pair whose cells reach past their faces it is
not the faces' direction.

**The three that stay** (traced on 2026-12-10; re-measured here, same
pairs):
- `a_fillet_turn_builds_at_the_chamfers_band…`: Plane `2v1` / Cylinder
  `12v1` share nothing. At the floor the plane's part (`part4`) and the
  cylinder whole part by `+3.4e-9` along the best of the five, inside
  the band. The carriers' samples come within `8.5e-6` at 90°.
- `the_needle_builds_then_refuses_at_the_turn_as_it_flattens`: Cylinder
  `3v3` / Plane `8v1`. 41 splits at the distance arm, and 40 departure
  splits on `4v3` / `7v1` with the cylinder `Structural`.
- `snowman::a_cut_ends_at_the_nearest_of_several_boundary_hits`: Plane
  `3v3` / `4v3`, both read as their faces (`part1` / `Inside`). The five
  read `−3.4e-4` and `−4.6e-4`; the samples come within `2.1e-5` and
  `3.8e-4` at 115.7°.

Whether these three are touching faces is still not determined. It
needs the faces' nearest points, which this probe does not refine.

**Not verified.**
- Every true gap above is read off carrier samples over the refused
  cells, a closed form (the tube walls, the nested spheres), or the
  geometry the test states, never refined from the faces' own points.
- `offer_rows::every_sphere_offer_passes_just_below_it` fails on this
  probe for its own rows: four `…_zero_band_…` raises read `Pass` where
  it wants a refusal. Not looked into, and not checked on main.
- Asks past the 360 s cap in the five timed-out tests.

## Routed rows fixed (2026-12-11, PR 8948)

The coaxial-tube-walls and nested-spheres cause has been fixed by
`a-cylinder-cell-sags-past-a-gap-of-a-few-band-widths-at-the-depth-floor-where-its-radius-reads-the-gap`
(closed). That fix covers `r2_the_thinnest_accepted_wall_still_validates`,
`r2_the_wall_has_a_nonempty_escalating_zone` and both
`nested_off_axis_…_subtract`. Their shapes are pinned `Embedded` at the
gate's budgets by three new `sweep` rows, which are red on main. The
three tests that stay are unchanged by it: none of them reads a
carrier's level. Not re-measured here.

## Traced (2026-12-14, the three that stay: faces' nearest points refined, re-measured on main)

**Harness.** `embedwalk/umbrella3-probe-dist`, MEASUREMENT ONLY, on main
`79fbd73d9e`, after PRs 8948, 8991 and 9028. It carries:

- `embedwalk/budget-remeasure-instrument`'s hook: the gate's ask (depth
  40, 65,536 pairs) logged and passed in `AtRestBody::validate`.
- `clearance::probe_face_distance`, new: two faces' least distance read
  off the faces' own points.
  - Each face is sampled on a grid of its window. A sample is kept only
    where `station_region` places it `In` or on the face.
  - Each boundary arc is sampled at 401 points.
  - The best eight pairs are refined by a pattern search over both
    sides' parameters, keeping a move only while its point stays on its
    face.
  - Beside that, `min_separation`'s bracket over the two faces at 2^18
    pairs. Its `lo` is a sound lower bound, and its `hi` is enclosed
    distances between stations the point door placed on the faces.
- A trace of the floor pair on the distance arm and on the departure
  arm. The departure trace gives the presentation states and the exit
  taken in `first_order`, with every `Unpresented::Local`/`Structural`
  site in `injective.rs` marked by its line.

**Runs** (hosted `probe.yml`, `sweep`, slow set, default ε):
49465863239 (verdicts), 49468778804 (the earlier pairs' distances),
49473877996 and 49475941022 (the needle's departure, marked). With
`embedwalk/split-cuts` (PR 9027) merged in: 49471794772.

**The three earlier pairs are truly apart, by thousands of bands or
more, so none is a touching pair.** On 2026-12-10 and 2026-12-11 the
refusals were missing separators, not ties. The band's zero is 1e-9.

| test | pair (2026-12-11) | refined least distance | `min_separation` bracket | nearest points |
|---|---|---:|---|---|
| `a_fillet_turn_builds_at_the_chamfers_band…` | Plane `2v1` / Cylinder `12v1` | `2.6180e-5` | `[2.6159e-5, 2.6190e-5]` | the plane's edge point (2.356e-4, 0, 0.9), 6.9e-9 from its vertex, against the cylinder's vertex straight above it. `2.618e-5` is `0.1 · tan 0.015°`, the lean in band at setback 0.1 |
| `the_needle_builds_then_refuses_at_the_turn_as_it_flattens` | Cylinder `3v3` / Plane `8v1` | `6.09e-6` at 1° (`5.48e-5` at 3°, `6.10e-4` at 10°) | at 1°: `[6.078e-6, 6.105e-6]` | the plane's vertex at the turn (0, 0.0723607, 0.1447214) against a point of the cylinder's edge 3.6e-8 from its own vertex |
| `snowman::a_cut_ends_at_the_nearest_of_several_boundary_hits` | Plane `3v3` / `4v3` | `1.87e-3` | lat 60: `[1.720e-3, 1.870e-3]`; lat −60: `[1.678e-3, 1.870e-3]` | the box's `x = 0.5` disc at its rim against the slab's near face beside its cap hole. The closed form is `0.999 − 0.99713 = 1.869e-3` |

On the needle, which body refused on 2026-12-11 was not recorded. Each
of the three needles that build holds the pair, and the table gives all
three. On the lat −60 snowman body, the point search stopped at a local
minimum of 2.1e-3. The bracket's upper end, 1.870e-3, is the true value.

**Re-measured on main: two pass, and the needle refuses elsewhere.**

| test | asks | now |
|---|---:|---|
| `a_fillet_turn_builds_at_the_chamfers_band…` | 12 | all `Embedded`: **passes** |
| `snowman::a_cut_ends_at_the_nearest_of_several_boundary_hits` | 68 | all `Embedded`: **passes** |
| `the_needle_builds_then_refuses_at_the_turn_as_it_flattens` | 51 | 49 `Embedded`; the 1° needle's fillet (asks 25 and 27) refuses `Uncertified { Departure }` at edge `3v3`, Cylinder `4v3` / Plane `7v1` |

What made the fillet's and the snowman's pairs certify was not bisected.
Main has taken many PRs since `7a8a776386`, PRs 8948, 8991 and 9028 among
them. PR 9027 changes none of the three: run 49471794772 gives the same
verdicts and the same needle states.

**The needle: cause, by arm.** This is the pair the 2026-12-11 trace
saw split 40 times at the departure beside `3v3`/`8v1`, with the cylinder
`Structural`. Now `3v3`/`8v1` certifies, and this pair reaches the floor:

- `clearance.rs`, `embedded`'s walk (`Bound::pair`): the departure arm
  answers `Split { Departure }` down to pair depth 75. The split then
  refuses `Uncertified` (the `CellBudget::Depth` arm, about line 2716).
  The distance arm is not reached.
- `injective.rs`, `first_order` (about line 17835): the shared edge `3v3`
  is an ellipse arc 6.09e-6 long, tier 3 `Crease(Convex)`, the normals
  0.89° apart. Both its ends, `18v5` and `5v3`, sit in both floor cells,
  with a corner at each.
  - The cylinder is `Structural(Vertices([5v3]))`, from `beside_curve`'s
    `unread_corners` arm (about line 8858). Two ellipses, `3v3` and
    `28v3`, meet at `5v3`, and no corner reading reads them with `18v5`
    in the cell.
  - The plane is `Local(None)`, from `beside_wall`'s three- or four-wall
    arm (about line 8538).
  - The unpresented exit (about line 18085) reads no notch and no seam,
    so it splits.
- This is the curved case of EMBEDCORNER's closed
  `a-short-shared-edge-between-two-corners-is-read-by-no-corner-reading`
  (PR 8126). That row states the remedy does not carry to a curved read
  edge, and that no witness reached one.

**Fix, and where it is routed.** EMBEDCORNER's ground (`injective.rs`'s
presentations). The narrowest sound fix extends `far_corner` from PR 8126
to a curved read edge: read `E` as one wall between its two corners, a
curve–curve corner at one end and a curve–line corner at the other.
Each other edge is read leaving its vertex into `E`'s face side, both on
the cylinder (`beside_curve`) and on the plane (`beside_wall`'s
three-/four-wall arm). A depth or a separator in `clearance.rs` does not
help: the cylinder's `Structural` holds at any depth. Filed, P1:
`embedcorner/a-short-curved-shared-edge-between-two-corners-is-read-by-no-corner-reading`.

**Residue.** None. The fillet and snowman rows pass on main, and the
needle is routed to the new EMBEDCORNER row. Whether this row closes is
the orchestrator's call.

**Not verified.**
- The point search is not a proof of a minimum. The brackets are the
  sound part: their `lo` is a lower bound at every budget.
- Only the default ε was run.
- Which change on main made the fillet and snowman pairs certify.

