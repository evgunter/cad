---
id: a-shared-vertex-the-chart-holds-on-one-clip-only-reads-no-zero
kind: issue
title: Two presented faces meeting at a vertex alone that no separator parts refuse: a circle through the vertex against a plane corner, two circles through one vertex, the fillet group, a torus's reflex corner against a plane
status: closed
opened: 2026-11-21
priority: P0
cost: M
closed: 2026-12-03
pr: 8044
---


## Finding

Found by EMBED's lane `embed/trace-cylinder` (2026-11-21), tracing the
cylinder buckets of the per-solid census (`measure/gate/census-c2a0c41f40.json`
on `embed/gate-measure`). **22 tests** of valid bodies refuse at their
door on it: 9 of the plane/cylinder edge bucket, 2 cylinder/plane edge,
8 cylinder/plane vertex, 3 cylinder/cylinder vertex.

`zero_of` (`crates/topo/src/injective.rs`) gives a chart presentation
its zero: the clips whose every edge is shared, and a shared vertex no
zero side holds (a "loose" one) read as the ONE corner of two clips on
different axes that both end at it. **As traced (main `c2a0c41f40`)** a
loose vertex that was the corner of no such pair had no zero
(`Unpresented::Local`), every cell holding the vertex read the same, and
the pair ended at `Budget(Depth)`, reported
`Uncertified { arm: Departure }` on the shared edge or vertex. **Since
`embed/clip-vertex`** a loose vertex adds a zero and never forbids one
(the dated section at the end). The partner is presented (`Of(Point)` or `Of(Side)`) in
19 of the 22.

Measured with the clips printed at the refusal (`CVZ` rows on
`embed/trace-cylinder-measure`), three shapes, each with `corners = 0`:

- **The vertex mid-side of one clip (10 tests).** Two edges on one
  coordinate line meet at the shared vertex (a vertex minted on a ruling
  or a circle where the partner's face touches it alone), or the line is
  a closed circle whose own vertex it is. The vertex is on that clip's
  edges and on no clip of the other axis. Examples:
  `sweep::all face_face_touch::a_bridged_rod_standing_off_the_plate_discovers_nothing`
  (clip `XHi` at `u = π`, edges `16v1` and `34v1` meeting at `30v1`, the
  vertex the plate's face shares alone), `a_minted_vertex_on_a_curved_face`,
  `a_ruling_lying_on_a_wall` (2), `axis_lap`, `edges_lying_in_a_face_part_wherever_they_lie`,
  `verbs_1031b_arcwind`; and the closed circle with its vertex,
  `a_cylinder_through_a_hole_tangent_to_its_wall` (2),
  `a_closed_conic_in_the_partners_face::a_boss_over_two_holes_tangent_outside…`.
  The step-import row `s58_iso_rectangle::merge_coplanar_faces_no_longer_turns_an_exact_body_into_a_wrong_one`
  reaches the same exit; its clips were not printed.
- **The vertex at a lone clip's end, its other edge no clip in the cell
  (9 tests).** The vertex ends the one clip's edge and the edge leaving
  it on the other axis is no clip: a seam ruling (two uses, never a
  clip; `wedge_through_a_full_turn_collar` 2), or a ruling across the
  seam from the cell (a near-full-turn face's start seen from its end,
  `full_turn_wall`, `review_m2_pr5`, `verbs_rim_r1_probes`; a fillet's
  rim ruling at `u = 0` from a cell at `u ≈ 2π`, `band_turn_overrun_fillet`
  2, `band_open_mixed_chain_shapes`, `band_closed_mixed_chain_shapes`).
  Whether the last group's cell is outside the face, touching its
  corner through the seam (`vacuous-reads-a-cell-at-a-corner-local-at-every-depth`'s
  shape), is not checked.
- **Neither arm (2 tests).** `a_closed_conic_in_the_partners_face::short_arcs_at_a_crescents_tip`
  and `::review3_a_meeting_off_the_carrier_says_so` exit at `zero_of`'s
  last arm (zero sides and a loose vertex together), with the plane
  partner unpresented too (`present_plane`'s edge-count arm). Not
  traced further.

## Valid or in band

Valid. The mid-side vertices are the ordinary trace of a partner face
touching a wall at one point; the seam and near-full-turn shapes are
rims built at their closed forms. A near-full revolve's gap of `1e-3`
rad is far outside the band.

## What a fix needs

For a vertex mid-side of one clip: landed as the clip's whole side
through the vertex (`Zero::Through`), not as a point on it. A point in
the middle of a side has the rectangle on both sides of it along the
side, so no first-order sign is read about it unless the separator
vanishes along the side's whole line; the plane is one that holds that
line, not `planes_through`'s vertex-alone plane.
For a lone clip's end beside a seam: the seam's line placed as a clip
on the cell's sheet, so the vertex is a corner. **Not built**; see
"What is left" below.

## Evidence

- Cheapest reproducer: `sweep::all a_closed_conic_in_the_partners_face::short_arcs_at_a_crescents_tip`
  (0.13 s, last arm); `sweep::all face_face_touch::a_bridged_rod_standing_off_the_plate_discovers_nothing`
  (0.21 s, mid-side).
- Checked: the printed clips and the vertex's edges, in all 21 sweep
  tests; the fix is not.

## Two halves of one cylinder across a seam ruling (EMBED lane `embed/iso-end`, 2026-11-22)

In these 2 the refusing pair is two faces of one cylinder carrier sharing a ruling that ends in the cell. Each face has one clip, its edge stopping at the shared vertex inside the cell's side, so both exit at `sides_are_the_faces`. Neither carrier signs the other, since they are the same carrier.

Measured on `embed/iso-end-measure2` (`origin/embed/gate-measure` @ `ebb2e6f8e` plus `embed/iso-end`'s diff), where each refusal is the same pair, test by test, as on the trace run that named the exits (`embed/iso-end-measure` @ `030c75763`, `CV_TRACE`).

- `editor-core::all emit_union_seam_rank::crossings_of_an_arc_cut_twice_name_apart_by_sense_in_every_member_order`
- `editor-core::all emit_union_seam_rank::crossings_of_seams_with_no_start_name_apart_by_sense_in_every_member_order`

## What landed and what moved (EMBED, lane embed/clip-vertex, 2026-11-22)

**What `zero_of` reads now.** A presentation's zero is the points of
its rectangle that lie on the shared cell, and a loose vertex adds a
zero and never forbids one:

- a lone loose vertex on one clip, on no corner, with no shared edge in
  reach: that clip's side, through the vertex (`Zero::Through`).
  `sign_on` reads it only under a plane that holds the side's whole
  line (`planes_through`: through a ruling), against a partner whose
  zero is none or the corner point at that vertex (`through_read`). It
  is read on a line edge only: a vertex on a circle's side names no
  zero;
- a loose vertex beside a wholly shared side leaves that side the zero;
  of several loose vertices the one at a corner of two clips is the
  point; anything else names no zero (`Zero::None`), read by the
  separator's value over the whole rectangle.

**Measured.** Main `a3d5ce89c` with the harness `ebb2e6f8e`
(`embed/clip-vertex-measure`), before and after on that one base, the
gate logging and passing (`CAD_GATE_PASS=1`), on 55 census tests: every
`2-refused` Departure row with a cylinder, torus/torus or cylinder/torus
pair in the modules this row, the corner-of-no-pair row and the bushing
row name (48 `sweep::all`, 3 `step-import::all`), and 4
`editor-core::all` rows that ask the bushing. 5,006 asks.

| | before | after |
|---|---|---|
| asks `Embedded` | 4,101 | 4,165 |
| asks `Uncertified { Departure }` | 745 | 681 |
| asks `Crosses` / budget / second-order | 64 / 95 / 1 | 64 / 95 / 1 |
| tests whose every ask is embedded | 0 | 5 |
| tests with more asks refused | | 0 |

`zero_of`'s `Local` exits were counted on an earlier run (main
`b99f71c3d`, the lane then stacked on `embed/straight-corner`, whose
plane reading moved none of these counts), in the 51 traced tests:
41,802 before, 11,702 after.

The five: `face_face_touch::a_bridged_rod_standing_off_the_plate_discovers_nothing`
(mid-side, on a ruling), `full_turn_wall::a_near_full_revolves_gap_is_out_at_both_doors`,
`review_m2_pr5::survives_angle_full_range_boundary_rows`,
`verbs_rim_r1_probes::a_near_full_period_open_arc_decides_its_sign_at_the_honest_lever`
(the lone clip's end across a near-full turn's gap) and
`a_closed_conic_in_the_partners_face::review3_a_meeting_off_the_carrier_says_so`
("neither arm"). Four more lose refusals and keep some:
`short_arcs_at_a_crescents_tip` 56 to 34 Departure asks of 128,
`a_boss_inside_a_hole_sharing_a_vertex_beside_the_tip` 70 to 42 of 144,
`axis_lap::an_axis_lap_builds_every_op_as_its_planar_twin_does` 12 to 8
of 34, `s58_iso_rectangle::merge_coplanar_faces…` 3 to 1 of 3. The other
46 keep their counts. The remaining 11,702 `zero_of` exits are all its
last arm (three zero sides, or two on one axis).

**The near-full-turn group's cell is outside the face's part** (the
row's unchecked question): the shared ruling and its vertex are the
face's START, a turn away in its chart and `1e-3` rad away in space, in
reach of the cell's ball at every depth and on no point of the
rectangle. The clips there name a side (or nothing), and the vertex,
which named nothing, used to refuse the cell.

## What is left of this row

Measured on the same run, each with its trace (`CVT`, `CVS` rows):

- **A circle through the vertex, against a plane corner**
  (`a_ruling_lying_on_a_wall::a_half_rods_rim_across_a_rods_wall_moves_with_its_flat_face`,
  `edges_lying_in_a_face_part_wherever_they_lie::a_keel_along_a_cylinder_floors_ruling_refuses_only_its_slit`):
  the wall is presented `Through(YLo)` and signed by its circle's
  plane, and the plane partner's corner point is not
  (`planes = (Some, None)`). **Unchecked** which of the corner's two
  derivatives fails. A corner one of whose edges leaves the vertex
  inside the circle's plane (a flat face resting in the rim's plane)
  would read exactly this, its derivative along that edge being zero,
  and would need that edge's side as its zero under a plane it shares
  no edge with, which `present_plane` does not offer.
- **Two circles through the vertex** (`a_cylinder_through_a_hole_tangent_to_its_wall` 2,
  `a_boss_over_two_holes_tangent_outside…`): both walls are presented
  `Through(YLo)`, and a side through the vertex is not read against a
  partner's own (`planes = (Some, None)`). By the
  tests' construction the two rims are tangent at the vertex, a
  second-order contact; that no first-order separator parts them is
  read off that, not probed.
- **A lone clip's end beside a seam** (`wedge_through_a_full_turn_collar` 2):
  the refusing cells exit at `sides_are_the_faces` now, not at
  `zero_of`; the seam's line is still no clip.
- **The fillet group** (`band_open_mixed_chain_shapes`,
  `band_turn_overrun_fillet`, `band_closed_mixed_chain_shapes`): counts
  unchanged; where `zero_of` was the exit the cell is now presented with
  no zero and the separator's value does not sign it
  (`a_turned_l_plates_run_builds_at_interval`: `planes = (Some, None)`).
  Not traced further.

## After the review (EMBED, lane embed/clip-vertex, 2026-11-23)

- **The circle's own plane is removed.** On the 55 census tests no ask
  is certified by it (switched off, every count is the same), and the
  tour's verdicts are the same without it. It signed the wall in the
  two shapes above and the partner then failed. What would bring it
  back is a body whose partner is strictly across a rim circle's plane
  at a vertex in the middle of the rim: a corner standing on a rim
  point with both its edges leaving the rim's plane, or the seam-clip
  case once a seam's line is a clip.
  `injective::presentation_rows::a_wall_and_a_corner_at_a_vertex_mid_line_certify_under_the_lines_plane`
  pins that such a pair is split today.
- **What "holds" is true of** (on the landing branch `8d34076a9e`).
  The wall row holds at both scalars, pair and whole body, on a dyadic
  build and on one off the grid (radius 0.7, block
  `[0.13, 0.7] × [-0.61, 0] × [0.3, 1.7]`), each as built, turned about
  a generic axis and a hundred units off, and mirrored across an axis
  plane. Before the cover read a joint's two stored ends as one line
  (PR 7322) the off-grid build's lower pair refused at `f64` and held
  at `Interval`: the ruling's two edges store the vertex's height as
  `0.3` and `0.30000000000000004`, and a cell across that ulp was not
  covered (`sides_are_the_faces`, 41 failures in the trace), so the
  wall never reached `zero_of`. Mirrored across a generic plane the
  block holds at `f64` and refuses at `Interval`, and the ring refuses
  at both, upstream of this reading
  (PCERT's `a-cylinder-rim-on-a-turned-frame-stores-a-rounding-in-its-axial-channel-at-f64`, its third sighting: the mirrored rim rows store a rounding in the axial channel) for the `f64` half; the `Interval` half is `a-generic-mirror-refuses-at-interval-a-body-that-holds-at-f64`, cause not isolated).
- **The one corner among several loose vertices is signed only where it
  is the first shared vertex** (review, by inspection): the
  vertex-alone plane and `anchor` take `near.vertices.first()`, and a
  corner point is zero only under a plane that lists its vertex. Not
  fixed and not pinned by a row; the reading is named and unsigned for
  the other order.
- **A flap tangent to the wall at the vertex only** (the right verdict
  is `Holds`) reads `Budget` at both scalars (the review's probe). No
  first-order separator parts a tangent pair.
- **Two circles through one vertex** are both cells with no zero now
  (a circle's side is not read), and are split as before. No test row
  of their own; `a_cylinder_through_a_hole_tangent_to_its_wall` is the
  census body.

## 2026-12-01: the unit landed; this row is what it left (EMBED orchestrator)

`embed/clip-vertex` (PR 7464) landed with EMBED's third landing
(`embed/wave3-land`): a cylinder's cell reads the side through a shared
vertex in the middle of a clip, and `iso_is_circle` says per surface
which coordinate lines are circles. The defect the row was filed for is
gone, so the title now names what is left, and the row moved here from
`work/embed/`. The four shapes are the bullets of "What is left of this
row" above, each with its census tests; "After the review" adds two
unpinned readings (one corner among several loose vertices is signed
only where its vertex is the first shared one; a flap tangent to the
wall at the vertex only reads `Budget`). None is traced to a cause yet:
the first step is to re-run those census tests on main and say which
exit each now takes. Its experiment row is
`docs/model-compare-log/rows/PR-7464.md`.

## Re-measured (EMBEDCHART, 2026-12-02)

On main (`embedchart/remeasure-main-a` `2bad554b95`) and stuck-typing's head (`embedchart/remeasure-stuck-a` `11051d7971`), alike except where said.

- **Circle through a vertex against a plane corner** (half-rod rim, keel): SAME, cylinder `Of(None)` × plane `Pair(Point,Point)` / `Of(Point)`, the vertex alone, both presented and unparted, depth 40.
- **Two circles through one vertex** (`a_cylinder_through_a_hole…` ×2, `a_boss_over_two_holes…`): SAME, both cylinders `Of(None)` or both `Of(Point)`, unparted, depth 40. (The two `a_cylinder_through_a_hole…` tests also give 12 and 24 `Crosses` asks on STUCK, not traced.)
- **Lone clip's end beside a seam**: `a_wedge_across_both_walls…` holds; `every_wedge_through_a_full_turn_collar…` SAME, cylinder `Local` at `present_chart_in`'s `!sides_are_the_faces(..)` return.
- **The iso-end pair** (`emit_union_seam_rank`, two halves of one cylinder): SAME, both `Local` at that return.
- **The fillet group** (not enumerable from the row; all 22 census rows of its modules): 10 hold; 4 SAME at `Interval` (cylinder `Of(None)` × plane `Pair`, unparted); 8 at other exits (`beside_curve`'s unread-corner and last arms, `graph`, `present_corner`, unparted `Of(Side)` pairs).
- **Moved**: `short_arcs_at_a_crescents_tip` to `departure`'s both-stuck return at depth 0 on main (plane × plane, both `Structural` at `beside_curve`'s unread-corner arm), and to `Budget(Pairs)` on STUCK (with `a_boss_inside_a_hole…`, plane `Local` in `present_plane`'s arm for two edges sharing no vertex); `axis_lap` to cylinder `Of(Through)` × plane `Structural` at the unread-corner arm.

**Split by exit.** The lone clip's end and the iso-end pair are the cover check at a clip's end, taken by `embedchart/clip-end-cover` with `zero-of-reads-local-where-a-shared-vertex-is-the-corner-of-no-one-clip-pair`. What this row carries now is **two presented faces meeting at a vertex alone that no separator parts** — the circle against a plane corner, two circles through a vertex, the fillet group's four, and the notched half-donut's reflex corner (from `vacuous-reads-a-cell-at-a-corner-local-at-every-depth`) — taken by `embedchart/unparted-vertex`. The crescent's tip and `axis_lap` are unread corners (EMBED's stuck-typing and EMBEDCORNER's corner rows) and are not this row's.

## 2026-12-02: traced, and the circle against a corner fixed (EMBEDCHART, lane `embedchart/unparted-vertex`)

Traced on `origin/embedchart/unparted-vertex-measure` (main `9b78a7cb3`
with the census door of `embedchart/remeasure-main-b` and a print of
each presented piece, its zero, and every separator's signs at the
unparted split, `TMP_UV`), dev profile at opt-level 1. Before and after
are one build (`TMP_UV_OFF` restores the old reading).

| witness | pair at the vertex | why nothing parts it | apart? | class |
|---|---|---|---|---|
| `a_half_rods_rim…` (3 of 4 refusals), `a_keel…` (2), `a_prism_edge…` (4) | cylinder `Of(None)`, the vertex in the middle of its rim circle's side, against a plane corner `Pair(Point, Point)` | a `None` zero is read by `ψ`'s value over the rectangle, which holds the vertex where every separator vanishes, so no separator can sign it; the heading plane signs the corner only. Nothing that holds the circle was offered | yes, at an angle in the plane square to the rim's tangent (half rod: wall `+z`, corner `−z` and `+x` at `(−1, 0, 1)`); the rim's plane holds the corner's `+x` edge, the sphere about the origin of radius `√2` parts them | the presentation hides the zero (a circle's side named nothing) and the separator was missing |
| `a_cylinder_through_a_hole_tangent_to_its_wall_*` (3 tests), `a_boss_over_two_holes…` | two walls, `Of(None)` both (rims through the vertex) or `Of(Point)` both (seam corners whose axes share the tangent) | the two rims are tangent at the vertex: the tangent cones are half planes bounded by one line | yes, second order: no plane through the vertex parts them | not owed a first-order certificate: `two-rims-tangent-at-a-vertex-alone-are-split-to-the-depth-floor-not-refused-second-order` |
| fillet group (`turned_and_moved_rounded_rectangles…`, `a_turned_l_plates_run…`, the overruns) | cylinder `Of(None)` against plane `Pair(Side, Point)`, **a shared edge in reach** | the wall's rectangle is a sliver at its face's end (`u ∈ (2π − 1.5e-14, 2π)`), the shared rim a rounding inside the cell's side and no clip of it; in the overruns no separator is built at all | not traced past the cover | not this exit: the cover at a clip's end (`embedchart/clip-end-cover`'s ground) |
| `a_notched_half_donut…` (1 of 3) | torus `Of(None)` against plane `Of(Curve)` across the meridian `18v1` | the torus's cell is the quadrant opposite the L's reflex corner, the vertex its rectangle's corner on no clip | yes | the presentation hides the zero, a different one (the rectangle's corner): `a-cell-in-the-quadrant-opposite-a-reflex-chart-corner-names-no-zero`; not the torus quadrant row's exit. After the fix the pair certifies at a coarser cell through the one-vertex path (the torus's parallel through the vertex, held by a sphere) and the walk no longer reaches this cell; the body's one refusal is now `sides_are_the_faces` (the sibling's) |

**What landed.** `zero_of` names a lone loose vertex on a circle's side
as that side through the vertex (`Zero::Through`), as it named a
line's: by the circle edge at the vertex, where the side's chart line
is a circle and the edge's carrier is one. `planes_through` holds such
a side by its circle's plane and by one sphere through the circle,
centred on the axis where `sphere_height` leans the normal at the
vertex furthest from both faces (every sphere through the circle meets
the vertex with a normal square to the tangent there). Each lists the
circle edge and its ends. `through_read`'s argument is unchanged: the
separator holds the side's whole circle and the partner's zero is
nothing or the vertex.

**What moved.** Through the census door, before and after on one
build: the half rod 4 refused asks of 9 to 1 (left: `present_chart_in`'s
`sides_are_the_faces`, a cylinder against a cylinder `Of(Past)`), the
keel 2 of 18 to 0, the prism edge 4 of 57 to 0; the notched half
donut's one refusal (of 3) moves from the reflex quadrant to
`sides_are_the_faces`, and read on past it its refusals drop from 18
to 14, all four unparted ones gone; every verdict that moved went from
`Refused` to `Embedded`, none from `Crosses`. The other witnesses' counts are
unchanged. The tour walk (`embed_walk`, release) holds 82 of 85 before
and after, every line identical; the three are the bench contacts'
`Crosses`.

**What is left of this row.** The tangent rims, the fillet group and
the reflex quadrant, each now a row of its own or a sibling's exit
(the table). The lone clip's end beside a seam is the sibling's
witness. The "one corner among several loose vertices" and "flap
tangent at the vertex" readings of the 2026-11-23 review are untouched.

## Closed (EMBEDCHART, 2026-12-03)

PR 8044 (`embedchart/unparted-vertex`) merged at head `42ac7bcc4a`. `zero_of` now names a circle's side through a lone vertex. `planes_through` offers the sphere through the circle beside the circle's plane, and the sphere's sign is read by `through_read`'s argument unchanged.
- Both reviewers approved with fixes, and the fix pass landed them.
- A ground-truth random-corner row guards the sphere's construction: red on an off-axis centre.
- Still open on its own rows: the tangent-rims question (refuse typed `SecondOrder` at the root?), and the mirrored wide wall that splits to the depth floor at `Interval` (`two-halves-of-one-wide-wall-mirrored-split-to-the-depth-floor-at-interval-and-hold-at-f64`, P2).
