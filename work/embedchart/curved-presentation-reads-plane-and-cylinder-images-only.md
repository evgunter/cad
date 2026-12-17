---
id: curved-presentation-reads-plane-and-cylinder-images-only
kind: issue
title: The curved presentation reads a harmonic image on a plane or a cylinder only, so a Projected image (a hyperbola or parabola section of a cone), a Villarceau circle, a non-coordinate harmonic image on a torus, and a spiric, fitted or general image still refuse at depth 0
status: closed
opened: 2026-10-29
priority: P0
cost: H
closed: 2026-12-03
pr: 8050
---

## Finding

From CURVEDEP (`departure-presents-no-curved-shared-edge`).

`present_curved` (`crates/topo/src/injective.rs`) reads a curved edge's chart curve where it has a form `Form::of` gives:
- a plane's image of a circle or ellipse carrier (`plane_conic`), a `Trig`;
- a cylinder's harmonic row winding the azimuth once with no linear height term, a `Trig`;
- a cone's `FocalSection` image, a plane's section ELLIPSE (`Focal`), read as a chart curve alone (2026-11-23, below).

Everything else stays `unread` (`Structural`), refusing at depth 0:
- **a hyperbola or parabola section of a cone**: it arrives as a `Nurbs` carrier with a `Projected` image, never as `FocalSection` (2026-11-23, below; the two cone cavities);
- a `FocalSection` image on a torus (a Villarceau circle), pinned unread by `injective::focal_rows::a_villarceau_row_on_a_torus_is_still_unread`;
- a harmonic image on a sphere or torus chart that is no coordinate line (a cone has none: its derivations are `ConeRim`, `ConeRuling` and `FocalSection`);
- `Projected`, `Spiric`, `Fitted`/`General` images;
- a plane face bounded by a spiric or spline carrier.

## What a fix needs

The column argument does not depend on the carrier. What is carrier-specific:
- an enclosure of the chart curve and its derivative over a parameter piece (`Harmonic::on`/`rate`);
- a separator's value along the face's image of the curve, tight at any parameter width (`Trig::psi`). A centred form over the piece is too loose.

For a cone's section ellipse the value form was not needed and is not built (2026-11-23): no separator that signs a cell beside one reads a value along the cone's image of it. The conic's own plane is zero along the arc by membership. At a ruling's corner the bisector plane through the shared ruling is zero along the RULING; the arc does not lie on it and is only decided to leave the ruling onto the face's side. And the cone's own carrier is read along the PLANE face's `Trig`. Were a pair to need a plane's value along the cone's image: the image `apex + v·(cos α·axis + sin α·radial(u))` over a focal chart curve is a trigonometric polynomial of degree 2 in the eccentric anomaly over `1 − e·cos E`.

- 2026-11-02 — moved from CLEARTAIL to CLEAR when CLEARTAIL merged back into CLEAR (the budget rule now counts P0/P1 only); id and body unchanged.

## 2026-11-18 — the two cone cavities read here once they have windows (EMBED, lane rational-window)

Main `c5bc653ae` with `a-rational-edges-whole-span-enclosure-is-unbounded-so-its-face-has-no-window`'s fix, f64, the cavity asked through the uncommitted `CavityGate` switch (`origin/embed/cavity-trace-measure`). Both rows that refused at the window now refuse here:
- `sf2b_r2_probes::r2_a_conical_wedge_hollows_with_hyperbolic_meridian_edges`: `Uncertified { a: 1v1, b: 4v1, shared: Edge(8v1), arm: Departure }`, receipt 14 candidates, 100 discharged, 2 refused, 88 splits, 33 certified;
- `shell7_seam_corner::a_three_quarter_turn_cone_frustum_hollows`: the same pair and edge, 14 / 161 / 2 / 149 splits / 25 outside / 34 certified.

`1v1` is the cavity's plane cap, `4v1` its cone wall, and `8v1` the hyperbola between them, a rational quadratic. The presentation trace (`CV_TRACE`) reads `Err(Structural) | Err(Structural)` for that pair at depth 0: the plane bounded by a spline carrier, and the cone's image of a plane section, both on this row's list.

On the at-rest gate's branch (`origin/embed/gate`, `9d271e43e`) with the fix's first form (the edge covers read through `Cover::aabb(0.0)`), `mesh` `lift_probes::the_spline_section_bodies_read_lifts_that_close` (the census's named row for its 37-test window group, a cylinder face) moves from the window refusal to `Uncertified { a: 4v1, b: 5v5, shared: Edge(17v1), arm: Departure }`. Not traced to its cell; its shape fits this row.

**Re-banded P0** (2026-11-18, the EMBED orchestrator's ruling on PR 7120): valid bodies now reach this row and refuse here, the conical wedge, the three-quarter cone frustum and the spline-section group's named row above, and a blocker takes the band of what waits on it. The `embed/lune` lane (PR 7113) reads a sphere face beside an off-axis circle by re-posing the chart; whether that is the general form for the images listed here is not settled, and this row's unit is cut after that PR's review.

## Instances in the per-solid census (EMBED trace lane, 2026-11-21)

Traced on main `c2a0c41f40` with the at-rest gate and prints at each
`Structural` exit (`embed/trace-cone-torus-measure`): **24 tests,
departure at an edge, cone/cone**, all f64. Two cone faces of one cone,
split by a plane cut (an ellipse or hyperbola, a `FocalSection` image on
the cone's chart) or by a Boolean through the apex, refuse at depth 0
by `departure`'s "both stuck" exit: both faces `Structural` in their
whole windows, both raised at `beside_curve`'s "a corner where a curved
edge meets another at a vertex of the shared cell, which no corner
reading reads". **Corrected 2026-11-23** (`embed/cone-image`, printed): the edge the
two faces SHARE is a ruling in every one of the 20 that are this cause;
the curved edge at the corner is each face's own, unshared section arc,
`pcurve=FocalSection carrier=Ellipse`; none holds a hyperbola; and 4 of
the 24 hold no focal row at all (below). Traced:
- `reach_cone_split::a_tilted_cone_cut_is_never_misread_by_containment`
  (faces `5v1`, `7v1`, `u` a whole turn, sharing two arcs `[0, 1]` and
  their vertices);
- `near_circular_sections::a_near_square_split_of_a_frustum_validates_its_halves`
  (the same shape);
- `a_cone_apex_meets_a_vertex::two_cones_through_one_apex_build_across_the_pose_families`
  (a Boolean result: two faces each holding the apex, the same exit).

The corner is unread because its curved edge is no image `present_curved`
reads on a cone (`reads_curve`), which is this row's ground; that the
shared arcs' images are `FocalSection` is inferred from the fixtures
(plane sections of a cone), not printed. All three refuse the same way
on PR 7115's topo diff. The other 21 rows are assigned by bucket,
unchecked. Valid bodies, so P0 at the gate's landing. Cheapest:
`sweep::all reach_cone_split::a_tilted_cone_cut_is_never_misread_by_containment` (0.21 s).

## Seven more census instances, plane against torus (EMBED collinear-cover lane, 2026-11-22)

Seven rows of the census's plane/torus and torus/plane Boolean buckets
were assigned by shape to
`vacuous-reads-a-cell-at-a-corner-local-at-every-depth` and are not
that row's. Run on `embed/collinear-cover-measure` with the gate and
the trace, each is refused with both faces `Structural` in the cell
(`departure`'s "both stuck" exit), raised at `beside_curve`'s unread
corner, the exit of the cone/cone instances above. The pairs:
- `sweep::all germ_plane_torus_frame::a_nearest_tie_in_band_on_a_bar_across_the_hole_escalates_by_name`
  (`3v1`/`5v5` across `14v1`);
- `sweep::all germ_plane_torus_spiric::the_donuts_spiric_poses_build_their_true_bodies`
  (`3v1`/`5v5` across `16v1`);
- `sweep::all germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body`
  (`3v1`/`6v3` across `7v9`);
- `sweep::all germ_torus_doors::a_chord_across_the_hole_is_pierced_not_passed`
  (`2v9`/`3v1` across `16v1`);
- `mesh::all lift_probes::a_ring_sits_in_its_outer_loops_polygon_but_on_the_ball_less_the_tube`
  and `mesh::all reach_probes::a_torus_wall_holding_a_spiric_ring_meshes_on_the_torus_row`
  (`2v5`/`3v1` across `6v7`);
- `mesh::all reach_probes::a_ring_stored_a_period_away_meshes_where_the_door_moves_it`
  (`3v1`/`14v1` across `10v5`).

The exit and the pair are printed; which edge's image is unread, and
that it is a plane section of the torus, is read off the fixtures.

## Three plane/cone instances (lane `embed/apex-separator`, 2026-11-21)

Three census tests the apex row (`a-cone-cell-presented-by-its-apex-side-is-signed-by-no-separator`)
held unchecked, traced on main `0c1eb97ad` with the gate (`CV_TRACE`):
their last cell pair is a cone part `Structural` at a shared conic edge
with no shared vertex near, the same before and after the apex lane's
change. Plane/cone, f64:
- `mesh::all reach_probes::ringed_curved_faces_that_still_refuse_answer_by_cause`:
  cone `1v1` `Structural` at `u ∈ (1.66897, 1.71806)`,
  `v ∈ (−0.03516, −0.03281)`, against plane `10v1` read by its curve
  (`Zero::Curve(XLo)`), shared edge `9v1`;
- `sweep::all a_ring_on_a_cone_face::a_box_edge_through_a_cone_wall_crosses_it_at_the_rings_corners`:
  cone `1v1` `Structural`, the plane `Local`, edge `8v1`;
- `mesh::all split_rulings::a_run_on_a_cone_face_cut_by_an_oblique_plane_meshes`:
  the plane by its side, cone `2v1` `Structural`, edge `19v3`.

## 2026-11-23 — the first unit cut from this row: a cone chart reads a plane section's image (EMBED orchestrator)

**Unit `embed/cone-image`. Letter H. Tier: dual** (a new certified enclosure, a trigonometric polynomial of degree two on a cone chart and degree four under a quadric separator, whose soundness is not to be believed by reading it). Stacked on the second landing branch (`embed/wave3-land`), which holds PR 7113's sphere reading and PR 7315's apex arm.

Why now: `embed/wedge-measure`'s final count (`work/embed/log.md`, 23 Nov) puts 269,522 of the 297,886 crease cell pairs the remetered reading refuses for good at no plane separator at all, presentations `Structural` or `Local` on one face or both. The margin is not what refuses there. PR 7113's review is done, which is what this row waited on.

**The unit takes:** the images on a CONE's chart that this row lists, measured on the 24 cone/cone census tests above and the two cone cavities (2026-11-18 section): a plane section of a cone (ellipse, hyperbola, parabola: `FocalSection`), any other harmonic image on a cone that is no coordinate line, and the corner those edges make at a shared vertex, as far as the corner is unread only because its curved edge is (`reads_curve`).

**Re-scoped by the lane's measurement, the same day** (next section): on a cone "a plane section's image" is the section ELLIPSE's `FocalSection` and nothing else. A hyperbola or parabola arrives as a `Nurbs` carrier with a `Projected` image, a cone has no other non-coordinate harmonic image, and the 20 census tests of this cause refused at the corner a shared RULING makes with a face's own section arc, not along a shared section. So the unit is: a cone's chart reads a section ellipse's focal image, at the corner and along the edge; no trigonometric polynomial is built.

**It leaves on this row:** a non-coordinate harmonic image on a torus chart, a Villarceau circle, `Projected`, `Spiric` and `Fitted`/`General` images, and a plane face bounded by a spiric or spline carrier (the two cone cavities' plane cap is bounded by a rational quadratic: the lane says whether they close without it). At the unit's close the lane rewrites this row's title and Finding to what is left.

## 2026-11-23 — a cone's chart reads a section ellipse's focal image (`embed/cone-image`)

**Re-scoped by measurement.** The unit was cut as "a cone's chart reads a plane section's image: ellipse, hyperbola, parabola". Printed on the landing branch `3e433e678` with the gate asking (`embed/cone-image-measure`, `measure/cone-image/`):
- 20 of the 24 cone/cone census tests refused at the root pair of two halves of one cone, sharing two RULINGS, both `Structural` at the corner where a ruling meets a half's own section arc (`FocalSection`, `Ellipse`). `reading` had no line arm on a cone, and `reads_curve` was false for the arc.
- 4 of the 24 hold no focal row: `a-cone-cell-near-two-shared-rulings-at-a-tiny-end-reads-local-at-zero-ofs-last-arm`.
- The two cone cavities' hyperbolas print `pcurve=Projected carrier=Nurbs` on the cone and bound their plane caps as spline carriers. Nothing mints a hyperbola or parabola as `FocalSection`. They refuse as before and stay here.

**What landed.**
- `Use::curve: Option<ChartCurve>` replaces `harmonic` and `wall`; `ChartCurve::Focal(Focal)` is the focal image, a Kepler azimuth and a harmonic slant. It holds the stored row's own image and is enclosed over a span by that row's chart box (`geom_brep::Pcurve::closed_form_span_box`, read at the interval scalar: the azimuth's hull of its two end evaluations, which is its range since it is monotone for `|β| < 1`, and the slant's chord-dip box, a superset). `Focal::of` requires `|β| < 1` of `β`'s whole enclosure.
- `Form::Focal`: `present_curved` reads the arc as a graph, alone in a cell and through a corner whose other edge is straight in the chart. Its image is read by no value (`Curved::psi` is `None`).
- `reading`'s line arm admits a cone: a ruling or a rim's arc shared, a section arc leaving it (`present_line_corner`).
- `chart_regular`: every one of those readings refuses a rectangle that holds `v = 0` or is a turn wide.
- A focal row gives the face's extent its enclosure (`row_of`), as a harmonic row does: without it a cone face with a section arc has no sheet and no coordinate line of it is placed.

**Measured** (f64, the 24 through the gate): 0 pass before, **12 after**, 11 of them with every ask `Embedded`. The other 12:
- the 4 with no focal row, unchanged;
- 5 at a curved corner at a vertex the pair shares alone, ruling or rim against a section arc (`a_needle_cone_cut_off_its_apex…`, `a_plane_moved_to_the_apex_band…`, `an_upright_cone_splits…`, the two `two_cones_through_one_apex…`): `departure-reads-no-curved-corner-off-its-shared-edge`, `a-torus-or-cone-corner-at-a-vertex-alone-reads-no-quadrant`;
- 2 at a corner of two section arcs (`every_op_on_a_cone_wall…`, `a_cone_face_met_on_its_axis…`): the same row's second bullet;
- `a_needle_funnel_cut_at_its_apex…` at `zero_of`'s last arm near the apex, no curved exit left;
- `lift_probes::every_loop_of_a_door_built_curved_face…` on a torus body.

**Found beside it:** `two-arcs-of-one-ellipse-stated-a-quarter-turn-apart-are-not-one-conic` (a cap cut under a generic tilt refuses on its cut cap at f64) and `an-interval-cone-cut-refuses-at-its-caps-two-arcs-and-beside-its-rulings` (the cut cone is embedded at f64 and refuses at `Interval`).

**Two sightings beside the 24** (same run):
- `mesh::all lift_probes::every_loop_of_a_door_built_curved_face_has_a_lift_that_closes` (4.7 s) passes its cone body and now refuses on a TORUS body, plane against torus across a spiric: `Uncertified { a: 2v5, b: 3v1, shared: Edge(6v7) }`, `{ 3v1, 5v5, 6v7 }`, `{ 4v1, 8v5, 21v3 }`, the torus's row on each edge `pcurve=Spiric carrier=Spiric`; exits `beside_curve`'s unread corner (1,107) and unread edge (231), `zero_of` (1,959). A spiric image and a plane bounded by a spiric carrier are on this row's list; which of the two refuses first was not separated.
- `mesh::all reach_probes::the_unit_funnel_cut_near_its_apex_meshes_at_every_delta` passes as a test with 72 asks `Embedded` and one `Budget { stop: Pairs { max_cell_pairs: 65536 }, a: 4v1, b: 7v3 }` (the gate log prints no kinds for it): a budget stop, the walk's (EMBEDWALK), not traced.

**On the landing branch once it took main (`8d34076a9e`), same day:** the bodies above refuse again at `f64`, not on the cone: main's anchored ellipse states a cap's two section arcs a half turn apart and `one_stated_conic` (now `same_content`) reads two conics, so the plane cap has no corner reading (`two-arcs-of-one-ellipse-stated-a-quarter-turn-apart-are-not-one-conic`, re-banded P0 there). The two halves of the wall hold when asked alone, in every placement. The 12-of-24 above was measured before that merge and was not re-run after it.

**Re-run on the merged tree** (`embed/cone-image-measure`): **1 of 24 pass** (`near_circular_sections::a_near_square_frustum_minus_a_box_builds`); the 11 lost each refuse on a Cone/Plane pair across a section arc. The cause is not this row's: the cap's two section arcs are stated a half turn apart and `one_stated_conic` did not read them one, which `embed/conic-symmetry` widens (`two-arcs-of-one-ellipse-stated-a-quarter-turn-apart-are-not-one-conic`). On the landing tree this unit delivers the cone's side of those pairs and the wall's own corners; the 11 return when that unit lands.

**After the dual review (the fix pass, same day).** No code defect; pins and one fold:
- the focal enclosure had re-derived `geom-brep`'s closed-form chart box; it now reads it, and `Focal` holds the image it evaluates;
- the extent's own reader is pinned (`clearance::extent_rows::a_focal_rows_extent_holds_its_arc_and_its_slants_extreme`); no body the kernel builds observes an extent drawn too small, since that takes a face sharing a cell with the wall and crossing it in the part left out;
- the side each reading presents, and the rectangle, are asserted (`injective::focal_rows`); the far-slant speed is pinned at each of its two call sites by a tall rectangle whose near speed would grant the vertex concession;
- a kept-apex cut is a body row (`a_cut_cone_that_keeps_its_apex_holds_between_its_halves`); 150 placements of the halves and 18 flaps at the ruling's corner are rows.

Left unpinned at body level on this tree: the cone's side of a cone/cap pair (the pair refuses on the cap), and `Reading::Conic` on a cone, which goes live with `embed/conic-symmetry`.

**The last pass (2026-11-24).** `Reading::Conic` is shut on a cone: no body reaches it, with or without `embed/conic-symmetry` (that pass's row, since replaced by `a-pair-sharing-two-arcs-of-one-conic-and-the-vertex-between-them-has-no-corner-reading`). `cone_regular` is stated defence: 18 funnels cut down to `1e-5` from the apex, the side off the apex kept, reach it in no rectangle. The duplicated closed forms left between `geom-brep` and the certificate are on PCERT (`a-chart-images-rate-and-enclosure-are-each-spelled-twice-in-geom-brep-and-in-the-injectivity-certificate`).

**With `embed/conic-symmetry` in the tree (2026-11-24, the last pass's second part).** A whole cut cone is `Embedded` at `f64` in every placement pinned (that tree's row `a_cut_cone_is_embedded_in_every_placement_and_its_wall_holds_alone`, gone with the two-half wall; with the needle, the near-flat cone and the kept-apex cut); the cap cut under a generic tilt still refuses on its cut cap, its two arcs stated a rounded quarter turn apart. At `Interval` every one refuses, pinned by what it refuses on. The admission of two arcs as one conic is pinned on bodies both ways: with the ellipse arm admitting none the embedded rows refuse; with it admitting every pair the generic-tilt cap cut and a pencil's cut cap (arcs of two different ellipses meeting on the seam circle, `a_cap_joining_arcs_of_two_ellipses_holds_above_its_cuts_and_refuses_below`) read `Embedded`. The cut-cone fixtures of the two units are one (`placed_cut`).

**Reduced (2026-11-30).** Since a full revolve's cone wall is one band, a wall cut's section is one closed ellipse and a cap cut's is cut in two by the wrap edge. Measured on the landing branch with the unit merged: the line corner (`reading`'s line arm on a cone, a focal image leaving a line zero) moves 46 census solids and the cut cones of `a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim` from a refusal to `Embedded`; the focal image as a curved presentation (`Form`), the closed-section join and its concession fire and move no verdict. An arm that certifies lands with a body whose verdict rests on it and a negative beside it, so the unit lands as the line corner, the focal chart curve it reads, the focal extent and `cone_regular`; the curved presentation is `a-cones-section-arc-is-presented-as-a-curve-by-no-reading` (branch `embed/cone-form`). The body rows: the base cuts above (thirty-two `Embedded`, two cuts pinned refusing at the wrap edge by name), a ball at the rim vertex the corner reads (`a_ball_through_a_cut_cones_wall_at_its_rim_corner_never_reads_embedded`), the pencil's cap of two ellipses (`a_cap_joining_arcs_of_two_ellipses_holds_above_its_cuts_and_refuses_below`). Wall cuts hold with or without the unit and are main's row (`a_split_cone_refuses_on_a_pair_holding_its_wall`). Left refusing: `a-pair-sharing-two-arcs-of-one-conic-and-the-vertex-between-them-has-no-corner-reading`, `a-cone-cut-whose-rim-vertex-lies-beside-the-walls-wrap-edge-refuses-departure`, `a-partial-revolves-cut-cone-refuses-departure-with-no-focal-row-on-its-section-arc`.

## 2026-12-01: the cone unit landed reduced; this row is the other images (EMBED orchestrator)

`embed/cone-image` (PR 7605) landed with EMBED's third landing
(`embed/wave3-land`) as the "Reduced" entry above says: on a cone it
reads a section ellipse's focal image where that image leaves a line
corner, and gives a focal row's face its extent. It adds no curved
presentation. A cone's section arc presented as a curve is
`a-cones-section-arc-is-presented-as-a-curve-by-no-reading` on EMBED's
slate with the cone rows. This row keeps the images the title lists and
moved here from `work/embed/`, since each is a reading on a curved
face's chart. Its `cost: M` was set before the cone unit was measured:
each image in the title is a unit of its own, so re-price it when the
first is cut. The unit's experiment row is
`docs/model-compare-log/rows/PR-7605.md`.

## Traced (EMBEDCHART, 2026-12-02)

Re-measured on main and stuck-typing's head (`embedchart/remeasure-main-b`, `-stuck-b`), traced on main (`embedchart/trace-curved-presentation` `8d0a9cf108`, `measure/embedchart-trace-curved-presentation.md`). The cone halves are EMBEDCONE's `a-cones-section-arc-is-presented-as-a-curve-by-no-reading` (a section ellipse's focal image) except the two cone cavities, whose image is a `Projected` hyperbola of a `Nurbs` carrier, which no focal form reads: they are this row's.

**One reading covers the spline (`Nurbs` carrier, `Projected` image on a cone, cylinder or sphere, or a plane bounded by it) and the spiric on a plane** (`SpiricImage::Cap`, which `clearance::curve_of` drops): per parameter piece, a sound enclosure of the chart image and a sound signed enclosure of its derivative, tight enough at a 64th of the span to decide the column monotone. Everything downstream reads a chart curve through `on`, `rate`, `at` and `wind` only; a value along the image (`Curved::psi`) is read only by the carrier arm, and no measured pair needs it. Probed (`TMP_CVP`, the carrier's interval image, not sound by argument): the two cavities' departure pair certifies by the graph separator (the next exit is a distance-walk `Budget(Depth)`, EMBEDWALK's); every plane side of the plane/torus tests is presented, and the plane × plane pairs on a line edge stop refusing, but no plane/torus witness turns, because the torus's side waits on `a-torus-wall-meeting-another-wall-or-a-parallel-reads-no-corner`. Per kind: the join (`wind`) for a closed image (the spline ring), and a continuation through a vertex (`continues`) for two arcs of one section. No witness holds a Villarceau circle, a non-coordinate harmonic image on a sphere or torus, or a `Fitted`/`General` image. The answer does not depend on stuck-typing, except that the fat bar's plane × plane pairs sharing two corners and no edge are read only with its per-vertex ask.

**A design question is open**: which curve the presentation encloses (the 3-D carrier through the chart's inverse, as `plane_conic` does for a conic, or the stored pcurve row, which `Boundary::extent`, the sheets and the lift read) and where that enclosure lives (`injective.rs` re-deriving what `geom_brep` knows, against PCERT's `a-chart-images-rate-and-enclosure-are-each-spelled-twice…`; or a new `geom_brep` API: `Pcurve::speed_bound` is unsigned). The two agree to rounding for every kind witnessed and differ for `Fitted`/`General` by the row's fit. Weighed by designers before a unit is cut.

## Decided: present from the stored chart image, `geom_brep` its one home (EMBEDCHART, 2026-12-02)

Two designers weighed the question on one problem statement (`briefs/design-curved-presentation.md` on `embedchart/briefs`, `89311c9b1f`) and **agreed**, independently, both at `likely`: a curved presentation reads the face's own chart image — the stored pcurve row on a curved face, and on a plane (which stores no rows, geom-brep's C4) the image `geom_brep` derives when asked (`chart_pcurve_over`, as `posed_use` already does) — and every fact the certificate reads about that image comes from `geom_brep`: its box over a piece (`Pcurve::chart_box`, which exists for every kind), a **new signed per-axis derivative box over a piece** (of which `Pcurve::speed_bound` becomes the magnitude), and whether the form is defined past the span. The certificate's own copies (`ChartCurve`'s per-kind `on`/`rate`, `plane_conic`, `clearance::curve_of`) go; `ChartCurve` becomes the lifted row and its period shift; `clearance::row_of` reads `chart_box`, so `Boundary::extent` stops being `None` for faces bounded by `Projected`, spiric-cap, `Fitted` or `General` rows; a closed edge's join and the step onto the same curve's next arc are read across the lift's joints (the next lap is the same row shifted by its closing deck element), not by running a formula past its span; every image kind is read or refused with a typed reason (a `Fitted` image with no derivative bound yet, a rational `General`, a projected piece on a chart's singular set); the separator value along an image (`Curved::psi`) becomes optional. Rejected: enclosing the 3-D carrier through the chart's inverse inside `injective.rs` (the trace's probe), which re-derives the row in the wrong crate, re-decides branches the row stored, puts a `Fitted`/`General` curve where the extent is not, and has no join; and row-based arms written in `injective.rs`, the right source in the wrong home. Grounds: geom-brep C4 ("a row is its placed image"; a lifted copy is the row with a deck element) and DESIGN's "a loop's position in its face's chart is its lift"; no ratified text changes. It subsumes PCERT's duplication row, claimed into this unit.

Not put to Ev: the designers agree and the answer elaborates ratified text without changing it (orchestration model: a faithful elaboration self-merges with its writeup; Ev reviews the backlog). Open for the unit to settle and state: where `sign_on` allows for a spline row lying off its carrier by the carrier's incidence; whether a 64th of the span is tight enough for a projected row's derivative box; the plane corner readings' frame map for a general row (an interval combination of the two axes' boxes); whether the run past a vertex is needed where the next edge is another curve (the corner rows' to measure). Villarceau and focal images become readable at no cost but no witness reaches them: a positive and a negative body row before admitting them.

## Decided: a corner reads a row only over its own span (EMBEDCHART, 2026-12-03)

**The question** came from PR 8050: may a corner read a chart row past its end, where the row (projected, NURBS) has no form beyond the vertex? PR 8050 refuses such a run (`Structural`). That refusal is what keeps both cone cavities refusing.

**Designers**: two, both Opus during the Fable outage. A `session_01BJC3B1sueqyQRepMKqHjrB`, probe `embedchart/design-rpe-A` `27e36bd54`. B `session_01BJC3B42qitGaQ3A6qp8cKZ`, probe `embedchart/design-rpe-B` `6baa23e35`. They had one problem statement (`briefs/design-run-past-end.md`) and no candidate answers. Draws are on `analysis/design-fork/run-past-end`. They agreed independently, both `likely`.

**Decided:**
- **Never read a row past its end, not even through a formal extension.**
  - A designed extension (end-span polynomial or end tangent) is signed by no separator: the graph separator's piece stays in the span, a plane needs the whole conic, and `Form::Row` gives no carrier value.
  - It could be made sound only by a curve lying on both surfaces past the vertex, which a non-closed-form row does not have.
- **Read the corner on the boundary itself, stopping at the vertex.** Which reading applies depends on how the other edge `O` leaves the vertex `V` along the column axis:
  - **Fold-back (new).** `O` does not advance past `V`'s column and is decided to leave onto the face's side. Then the face has no point past that column. The presented region `R` stops at `V`'s column, and the curve is read up to `V`. Its zero is the curve within its own span, signed by any separator that vanishes on it (the graph separator over the carrier's own span).
  - **One run (exists).** `O` advances past the column. The curve up to `V`, then `O`, read as one run, at any angle.
  - **Otherwise:**
    - `O` turning back reflex, or undecided → `Structural` or `Local`, as today;
    - `O` curved, or the curve's own next arc → unchanged, out of scope.
- **Closed forms (harmonic, spiric, focal) keep their continuation.** It is a real curve on both surfaces. B measured dropping it for every row on a 60-test census sample: 196 asks lose `Embedded` and nothing gains.
- **Rejected: keep refusing, reading by the run only.** It fails on these bodies. The cone's other edge is a rim in `V`'s own column; measured, 0 of 4 and 0 of 3 asks.

**Measured** (both probes): the cavities' cap × cone pair across the hyperbola certifies — wedge 4 of 4 asks, frustum 3 of 3 when the pair is asked alone. The whole solids then refuse first at the outer cone × cavity cone distance walk (EMBEDWALK's), as the trace predicted.

**Not put to Ev, my call.** The designers agree, and no ratified text changes: DESIGN and the crate pages are silent on reading past a span, and this elaborates the "Decided" section above. It is reversible, since the fold-back adds a reading and removes none. The alternative was an `[ev]` PR holding a P0 for an agreed answer. Ev reviews it retroactively from this section and the log.

**Built by** `a-corner-of-a-row-with-no-form-past-its-end-refuses-where-the-boundary-reads-it` (unit `embedchart/fold-back`).

## Closed (EMBEDCHART, 2026-12-03)

PR 8050 (`embedchart/chart-image`, merged at head `eea8d9b606`) builds the decided design. A curved presentation reads the face's own lifted chart row (`ChartCurve` over `Arc<Pcurve<Interval>>`): its enclosures come from `chart_box`, and its rates from `Pcurve::rate_box` in `geom_brep`. Projected, spiric-cap, fitted and general rows are presented by their enclosures (`Form::Row`), and a closed row that is not a closed form is read across the lift's joint (`ChartCurve::deck`/`wind`).

The residue is on its own rows:
- **The cone cavities**: a corner reading a row past its end, decided above. Row `a-corner-of-a-row-with-no-form-past-its-end-refuses-where-the-boundary-reads-it`, unit `embedchart/fold-back`.
- **A cone's hyperbola or parabola section** is minted as a projected row while it is an exact conic: `work/embedcone/`, P2.
- **The plane image** is rebuilt per cell: `work/embedchart/`, P2.
- **The geom-brep / certificate double spelling, re-scoped to its residue**: `a-chart-images-rate-and-enclosure-are-each-spelled-twice-in-geom-brep-and-in-the-injectivity-certificate` (P1, standing alone).
