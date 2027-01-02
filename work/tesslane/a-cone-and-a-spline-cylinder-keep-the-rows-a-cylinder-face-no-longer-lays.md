---
id: a-cone-and-a-spline-cylinder-keep-the-rows-a-cylinder-face-no-longer-lays
kind: issue
title: A near-cylinder cone and a spline-stored cylinder keep the lattice rows a cylinder face no longer lays
status: open
opened: 2026-11-23
priority: P2
cost: H
design: true
---


The chart lane lays no rows on a cylinder face since PR 7526 (`mesh/src/chart_table.rs`, `AnalyticRow::lattice_rows`, the cylinder arm), which took the notched and holed pipe walls from 1.2 to 223 times the rectangle lane's triangles to 1.0–1.5 times. Two faces that are a cylinder in all but name keep the density that unit removed:

- **A cone of half-angle near zero** keeps its graded rows (`lattice_rows`, the cone arm). The unit kept them on one probe that took rows off cones and saw cones refuse (PR 7526's stage-1 lane-wide run: `reach_probes::a_cone_face_bounded_by_a_section_ellipse_meshes_on_the_cone_row`, `a_cone_face_through_its_apex_meshes_*`, the funnels, `a_cone_wall_holding_a_ring_meshes_on_the_cone_row`, CertificateExceeded in the development with no correction on the cone row). No row pins why a cone needs its rows, nor how a near-cylinder cone compares.
- **A cylinder stored as a spline** (a lofted circle's wall) takes the NURBS lane's per-cell lattice (`mesh/src/trimmed.rs`, `per_cell_candidates`), its rows set by the spline's Hessian budget, not by the chart.

**Expected to close with** the lane-wide correction, `a-refused-certificate-adds-a-point-and-no-face-sizes-below-delta` (`tesslane/certificate-decides`): with the correction on every row, a cone's rows can be measured off the same way the cylinder's were.

**Measurement owed:** the cone's rows off with the correction on, over the `mesh` suite and `sweep`'s meshing modules at three ε: refusals, correction rounds, and triangles against the rows, per face family (near-cylinder cones of half-angle 0.01° to 5° named apart); and the lofted circle's wall against the analytic cylinder of the same radius and height at the same δ.

## The cone half, measured (2026-12-05, the rectangle measurement's second pass)

Branch `tesslane/rectangle-measure` @ `148358f8512`, `measure/rectangle-lanes/cones-mesh.md` and `cones-sweep.md`; a switch stops the lattice arm laying `AnalyticRow::lattice_rows` on a cone and leaves `trimmed::reach_graded`'s rows in; the correction is on. `mesh` suite, release, at δ, the cone faces the chart lane takes on main (none a rectangle), rows off against rows on:

| group | cells | refuse with rows off | of those that mesh, triangles off over on: median / total |
|---|---|---|---|
| neither near the apex nor slender | 95 | 43 | 1.00 / 1.13 (p90 1.67) |
| through the apex | 92 | 42 | 0.10 / 0.044 |
| near the apex (least over greatest apex distance under 0.1) | 32 | 7 | 0.18 / 0.061 |
| half-angle under 5° | 30 | 6 | 0.037 total |

- **Every refusal is a budget's end.** In the debug run over `reach_probes` and `split_rulings`, 288 `CertificateExceeded` cells over the three δ each spent `MAX_CORRECTION_ROUNDS` (6) with 98 or more points added, the bound at the refusal a median 7 times δ and at most 94; 40 `FoldedTriangle` cells each spent the fold's 6 rounds. So the correction's point rule is in question alongside the rows.
- No face that meshes is over δ. `lattice_rows`' sentence that a rowless face ending near its apex "holds triangles truly past δ" is stale with the correction on: such a face meshes within δ or refuses typed.
- Where the rowless face meshes through or near the apex it takes about a twentieth of today's triangles. So today's rows are far too many there, and no rows is too few on four faces in ten.
- `sweep`: 3 of 9 ordinary cells and all 13 through-apex cells refuse at δ.
- Not switched off: `reach_graded`'s rows (`GAP_TURNS`).

**What it leaves open, and why this row is re-banded P2, hard, with a design question.** What a cone face the ruled walk does not take should lay. A candidate cause to test first: the lattice arm triangulates a cone in its development (unrolled flat), and on the cylinder that plane lost to the column-strip metric with this same signature (`AnalyticRow::trimmed_metric`'s doc: 180 of 900 cells `CertificateExceeded` with the budget spent). A strip metric on a cone needs its own answer at the apex: `AnalyticRow::development`'s doc says the chart there can make a zero-area triangle of the apex's copies and two points of a ruling.

A cone rectangle is not this row's: on the ruled walk it lays no rows (`rectangle-faces-move-to-the-chart-lane`).

**Evidence from the angular cap's review (2026-12-07, PR 8686).** `reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice`, the half below a cut at `h = 10⁻³`: a cone of largest radius 2.0e-5 meshed at δ 10⁻³, so every chord of it certifies far inside δ, still takes 358 triangles, its rows laid every `ρ_max` times the angular cap (9π/32) along a slant of 10⁻³ (about 113 rows; measured 166 rows with the realized column, 420 triangles at π/4). The rows' floor (`AnalyticRow::lattice_rows`, "no row within the radius every chord certifies at") compares a chord's sag with the lattice's own sag at its widest radius, not with δ, so a face whose every chord is within δ keeps them.

## A straight spline cylinder's rows are the certificate's pieces (2026-12-26, DEMOS)

The round collar of the tour's `duct_adapter` is a lofted circle's wall, a
quarter turn to a face, 20 mm tall, at δ = 5e-4. Its faces 14–17 (radius 40 mm)
take 757 triangles each and 30–33 (37 mm) take 719. Their whole-patch schedule
is 22 × 1 and 21 × 1, and the grid laid is 352 and 336 cells, which is 16 bands of
one row each (`bands` is 16 in their tess-budget rows).

So the Hessian budget does not ask for these rows: `mvv` is 0 and `muv` is
4e-17. `NurbsCellGrid::band_schedule` cuts a band at every `v` cell boundary, and
a rational face's cells are the 16 pieces that `RATIONAL_CERT_SPLITS`
(`crates/geom-brep/src/patch_bound.rs`) cuts each span into to tighten the bound.
Its doc says that it "sizes no mesh directly", and here it sets the rows. The
16 bounds are equal up to rounding if the wall is the straight cylinder that it
is; the per-cell values were not dumped, so that is **unconfirmed**.

A sensible count is the analytic cylinder's: two triangles for each rim chord, so
about 48 with the 24 chords a quarter that the rims have now, and 10 for the 5
chords that δ needs.

- 2026-12-26 — **The spline half is done** (`tesslane/spline-wall-rows`). The reading above is right: the 16 reading pieces were the rows. They are not lines of the lattice any more, so a quarter turn of a round lofted straight is one row, with no node inside it, at a delta of 1e-2 of its radius: 40 triangles. What stays open here is the cone.
