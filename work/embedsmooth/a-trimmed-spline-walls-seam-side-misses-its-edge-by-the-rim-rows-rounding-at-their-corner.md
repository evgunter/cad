---
id: a-trimmed-spline-walls-seam-side-misses-its-edge-by-the-rim-rows-rounding-at-their-corner
kind: issue
title: At the corner where two trimmed spline walls' seam meets the row that trims them, the seam side starts a rounding off its edge, so the pair splits to the depth floor
status: closed
opened: 2026-11-25
priority: P0
cost: M
refs: [a-trimmed-free-form-face-has-no-window-in-the-injectivity-engine, edge-piece-misses-a-chart-sides-stored-carrier-by-the-charts-rounding]
branch: embedsmooth/lift-corners
closed: 2026-12-09
pr: 8821
---


## Finding

Found by lane `embedwalk-trimmed` (branch
`embedwalk/trimmed-freeform-window`), measuring.

With a trimmed spline face given a window (the knot domain, read as
`Region::Trimmed`), the at-rest gate's ask on
`encl_curved_loft_shell::shelling_the_vase_refuses_at_a_walls_fit_and_its_cap_moves_alone_onto_a_wall_row`
(sweep: the vase with its bottom cap moved alone onto the walls' row
`v = 0.025`) gets past the window and refuses

`Uncertified { a: FaceKey(3v1), b: FaceKey(4v1), shared: Edge(EdgeKey(6v1)), arm: Departure }`

at the depth floor (`max_cell_depth: 40`), on the cell pair
`(0.9990234375, 1.0) × (0.0244140625, 0.025390625)` of wall 3 against
`(0.0, 0.0009765625) × (0.0244140625, 0.025390625)` of wall 4: the
corner where the walls' shared seam meets the rim row that now trims
both. The unmoved vase, whose walls are whole patches, reads
`Embedded` (984 discharged, 364 certified).

Both pieces present (`whole == false`): each zero is
`Zero::Side` on the seam with `stops: [the corner vertex]`, its
rectangle clipped below at the rim row's stored image
`v = 0.024999999999974973`. The seam edge starts at the joint
`v = 0.024999999999999998` (the reproducer's own comment states the
2.5e-14 gap), so the side runs that rounding below its edge's end and
reads `on_edges == false`. A side with no parameters read
(`Along::whole` false on a spline chart) is under the graph only where
it lies on its edges (`Along::under_graph`), so no separator parts the
pair, and every smaller corner cell reads the same gap. One cell above
the corner the same sides read `on_edges == true` and certify.

## What is needed

Read the seam side at the corner as ending at the vertex both its clip
and its edge reach, the gap between the row's stored image and the
seam's joint charged as the chart's rounding (as `chart_slack` charges
an extent's copy), or have the rim row's image and the seam's joint
agree. The whole-patch case never meets it: there the row is the
domain's exact bound.

## Re-measured on main (lane `embedsmooth/seam-corner`, 2026-12-03)

At `2e60acaa5a` (PRs 8027, 8028/8029/8036, 8054 and 8114 in),
`topo::clearance::embedded` asked directly over every face, default
budgets, ε 1e-9. The vase as `vase()` builds it ("dyadic"), and the
same loft with its heights and radii scaled by 1.1 and raised 0.1
("non-dyadic"):

| | as built | turned (generic axis, 0.7) | turned, then 100 out | mirrored, rows completed |
|---|---|---|---|---|
| dyadic, unmoved | Embedded | Embedded | Embedded | Embedded |
| dyadic, cap moved | refuses | refuses | refuses | refuses |
| non-dyadic, unmoved | Embedded | Embedded | Embedded | Embedded |
| non-dyadic, cap moved | refuses | refuses | refuses | refuses |

Every refusal is this row's: `Uncertified { a: FaceKey(3v1), b:
FaceKey(4v1), shared: Edge(EdgeKey(6v1)), arm: Departure }`. Non-dyadic,
the rim rows store `v = 0.022727272727260814` against the seams' joint
`0.02272727272727273`: the same 1.2e-14 shape. At `Interval` the vase
does not loft (`Skin(Section { section: 0, source:
Segment(Structure(Built(CarrierWeightNotAPoint { index: 1 }))) })`, the
semicircle's weight), so it pins there, before any move.

## Where the 2.5e-14 is born

The door computes the row once. `topo::replace_face_offset` moves the
cap, and `offset_derive::level_row` reads the wall's net level in the
plane's normal, bisects the plane's root along the wall's column at
`u0` to the last bit and extracts the row there (`wall_row`): `v =
0.024999999999999998`. Each corner is `plane_spline_root`, the same
bisection along the seam's carrier, which is that column: the same
`0.024999999999999998`, so the seams start at it (traced with prints:
four `level_row` and four `plane_spline_root` calls, all with that
value and the same bracket). The rim is stored as the cap and wall's
`Intersection`, its carrier the extracted row; its z rounds to
`0.049999999999999996`.

The rim's row on the wall is then a second computation. The door drops
the rows on edges at a moved vertex and leaves them to completion
(`topo::test_support::completed`, or the finish). Completion's NURBS
arm (`pcurves::mint::nurbs_iso_derive`) offers the boundary rows `v =
0, 1` and the columns, which the probe refuses, then measures the map:
the chart foot of the carrier's two ends (`derive_chart_foot` →
`edge_nurbs::chart_foot` → `NurbsSurface::project`), and offers the row
at the start foot's `v`. The projection stops once the point is within
`projection_policy::PROJECT_EPS_POINT` (1e-13 m) of the wall, and the
wall moves 2 m per unit `v` there, so the foot's `v` is good to about
5e-14: it reads `0.024999999999974973` at both ends, and the probe
takes that row. The seam's joint is the door's root, read off the
seam's own `Chart` description (column `u = 0`, `at0 = 0`, `rate =
1`).

So the row's stored value and the seam's joint are two computations
of one quantity (where the plane meets the seam, in the wall's chart):
an exact bisection the door ran, and a foot measured again from the
carrier the door extracted at that bisection's value.

The defect reproduces and closes on that alone: with the measured
row's fixed channel replaced by `0.024999999999999998` (an experiment
in the mint, not a fix), the moved vase reads `Embedded` as built.

## For the orchestrator: the fix is a fork

Every fix crosses into another program's construction, so the lane
stopped at the trace. Viable answers:

- **(b1) Completion reads the corner the body states.** In
  `nurbs_iso_derive`'s measured arm, the fixed channel of a measured
  row (or column) is offered first at the chart value the neighbouring
  edge's image states at the shared vertex (the seam's `Chart` column
  on its own wall; on the other wall, the stated map the wall-seam arm
  already offers), and the foot only where none states it. The probe
  still judges each candidate. One value, the door's. Ground:
  CHARTTAIL (`crates/topo/src/pcurves/*`). It moves every measured row
  whose neighbour states its corner, body-wide, by up to the foot's
  ~1e-13 m, and the order of completion matters where the neighbour's
  own row is minted too.
- **(b2) The door states the row.** The level-row lane knows `v`, so
  the plan carries it and the door writes the wall's row for the rim.
  Ground: SHELL (`replace_face.rs`'s mutation) and `offset_derive.rs`.
  It reverses the door's "drop, and let the finish complete" and reads
  against `[one-way.places]`' "so no producer mints to close", so it
  is a ratified clause's question.
- **(b3) The rim is described as the wall's row.** The rim is exactly
  the wall's row at `v`, so `Chart { surface: wall, IsoLine row v }`
  describes it, and completion takes the stated image. It changes what
  the level-row lane records (an `Intersection` today, which the vase's
  own test asserts, and which readers of the pair use).
- **(a) Read the gap as the chart's rounding** at the reading
  (`injective.rs`). It leaves the two computations in place; the
  program's preference is against it.
- **(c) Converge the foot to the bit** on a carrier that is an exact
  iso. Two computations that agree by precision, not one value.

**Sweep for the shape** (a stored image measured by a foot while the
joint it meets is computed exactly elsewhere), with `grep -rn
"derive_chart_foot(\|\.chart_foot("` over `crates/`:

- `pcurves/mint.rs`, the measured row/column arm (`f0`, `f1`): this
  row.
- `pcurves/mint.rs`, the wall-seam arm's `at_foot` column (a chart
  wider than the face it trims): the same shape on a column, whose
  value is measured while the row across it states the corner.
  Unmeasured.
- `pcurves/from_computed_rows.rs`: a test row, not a mint.

Blind spot: the general image's feet (`derive_general_image` →
`edge_nurbs::chart_image`) and the analytic charts' closed-form
inversions are no `chart_foot` call, so the grep cannot see a general
image or an analytic row whose end misses a stated joint by its
inversion's rounding.

## 2026-12-03: weighed: the certificate reads corners from the lift (EMBEDSMOOTH orchestrator)

Two designers (both Opus, by Ev's instruction while Fable is out), given the finding and trace only, agreed independently and both corrected the brief's premise. The defect is not that the producer computes the row twice. It is that the certificate's `clearance::boundary_of` reads each row's chart ends as `row.pcurve.eval(t)`. `[one-way.places]` (fork 271, approved on PR 6975) says an image stores the line it holds and its map, never its ends, and that a row/column corner is the meet of the two held lines, read from the lift (`Lift::joint_point` / `Lift::exit_point`). Every other corner reader (the rectangle certificate, the chart region, the spline trim, `spline_known`, the offset door) already reads it that way. Two independent computations of a corner agree only to rounding (EMBED's census measured 1–4 ulps in about a third of 20,000 joint reads), so a producer-side fix closes this vase and leaves the class open. The fix: `boundary_of` takes a use's chart ends from the lift. No ratified text changes; not Ev's. A cleanup both noted, not taken: the door discards the row it extracted (`level_row`), which completion then re-measures to projection precision. Rows this bears on: EMBED's `a-vertexs-reading-on-an-edge-is-spelled-privately-by-each-reader-that-joins-at-it` (this is its row/column half), EMBEDCHART's `the-lift-reads-a-rows-ends-as-points-at-f64-so-a-joints-two-rows-read-a-rounding-apart` (its missing home now exists), and the false claim in `Lift::joint_point`'s doc that every corner reader reads it.

## Built (`embedsmooth/lift-corners`, 2026-12-05)

`clearance::boundary_of` takes each use's two chart ends (`Use::image`,
`[at t0, at t1]` by the row's `plus`) from the loop's lift, as
`crates/topo/README.md`'s lift row states for a reader that works in
enclosures (Ev, PR 7991): at each joint, one enclosure of the joint's
point and of both images' own values there. The point is
`Lift::joint_point` / `Lift::exit_point`: the meet of the two held
values where a row meets a column (`[one-way.places]`, fork 271), the
image's own value at a cut between two images on one line or at an
image that holds no line. The three come from one new accessor,
`Lift::joint_reading(i, exit)`; where a row has no neighbour (an open
run's end, the closure joint of a loop that winds) its own value stands
for both. The use leaving a joint and the use arriving at it hold the
same enclosure (save a winding loop's closure joint, where each holds
its own image's end), so no reader compares two readings of one joint. At
this corner the seam's end now reaches the rim row's held value
`0.024999999999974973`, the clip line, and the side is on its edges.
`Iso::at`, the curve and `extent_of` (whose corner meet is EMBEDCHART's
`lifted_rows`/`Meet`) are as they were. The whole-patch test
(`iso_bounded_domain`) reads its corners from the lift too, as points:
at a corner both rows read one meet, so its closure check compares at
cuts alone, and a row whose map stops short of its column by more than
a few ulps reads as the whole patch, resting on the joint concession.
Where an image stops short of its corner, the hull extends its end to
the meet, and the cover's readers take that stretch as the edge's on
the same concession (`injective::Use::image`). The pose path
(`clearance::chart_use`) still reads map ends:
`work/embedsmooth/a-poses-uses-read-their-ends-off-the-map-not-the-joints-enclosure.md`.

Pinned by `self_intersection_proves_injectivity::the_vase_with_its_cap_moved_onto_a_wall_row_is_embedded_in_every_pose`
(slow set): the moved vase, dyadic and non-dyadic, as built, turned
about a generic axis, turned then 100 out, and mirrored with its rows
completed, `Embedded` in all eight at ε 1e-9 and 1e-6; red on main
(`Uncertified { 3v1, 4v1, Edge(6v1), Departure }` as built). The
unmoved vase is `Embedded` in all eight poses on both trees, receipts
unchanged. At `Interval` the vase does not loft; INLANE's
`an-enclosure-carrier-holds-point-weights-and-knots` and
`an_arc_loft_seams_its_rational_wall_at_every_spacing` cover that.

On the tree merged with main the vase is the one verdict this unit
moves. `a_nodes_corners_hold`'s off-grid `∪` mirrored
(`work/embedchart/a-crosss-cap-and-wall-refuse-across-their-rim-at-interval.md`)
and the crossing rods' `A ∪ B` and `A ∖ B` mirrored
(`work/embedchart/a-clips-edge-end-a-rounding-wide-at-interval-reads-as-reaching-the-cell-past-it.md`)
held at `Interval` on this branch before the merge; on main they hold
since EMBEDCHART's K (PR 8328), whose pins it removed, and they hold
under the enclosure as well.
The remaining readers of a row/column corner off a row's own image are
filed on CHARTTAIL:
`work/charttail/four-readers-still-read-a-row-column-corner-off-a-rows-own-image.md`.

## Reconciled with EMBEDCHART's design K (2026-12-09)

Main gained PR 8328 (`embedchart/clip-end-k`), which read an image's
end at a corner as the meet only where its map ends within `few_ulps`
of it (`clearance::corner_or_map`), the map's end elsewhere. That
guard leaves this row's 2.5e-14 gap unread, and it contradicts the
lift row's enclosure reading for the certificate's door (Ev, PR 7991).
Merged with the enclosure kept: `clearance::image_ends` now hulls
`Lift::joint_reading`'s three points; `corner_or_map` is gone; K's two
`clearance::image_end_rows` rows are restated for the enclosure.
