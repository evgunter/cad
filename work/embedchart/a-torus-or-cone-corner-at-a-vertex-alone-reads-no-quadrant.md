---
id: a-torus-or-cone-corner-at-a-vertex-alone-reads-no-quadrant
kind: issue
title: The vertex-alone quadrant reading covers a plane, a cylinder and a sphere's line-and-curve corner only: a torus's corner of a parallel and a wall image, a cone's corner, and a sphere's corner of two curves, at a vertex the pair shares alone, still read Structural
status: open
opened: 2026-11-17
priority: P2
cost: M
refs: [departure-reads-no-curved-corner-off-its-shared-edge, curved-presentation-reads-plane-and-cylinder-images-only]
---

## Finding

`topo::injective`'s `vertex_corner` admits a corner at a vertex the
pair shares alone on two charts: a plane's line edge and conic, and a
cylinder's coordinate line and harmonic chart curve.
`present_vertex_corner` reads it as the quadrant of an affine chart
about the vertex. Its first axis is the straight edge's direction, and
its second leans off the curve's tangent. The curve is carried into
those coordinates by an affine map of its harmonic form.

Three kinds of chart fall outside it, and `beside_curve` still says
`Structural` for each:
- **A torus's parallel against a spiric wall image.** The line
  readings (`reading`, `Reading::Line`) read this corner with the
  parallel shared. At a vertex alone the quadrant's lean needs the
  curve in the leaned coordinates. A `ChartCurve::Wall` is not closed
  under an affine map: its `u` is an `atan2` of its parameter, and its
  `v` is linear in it. Reading it needs `leaves_line`'s two rates taken
  in chart coordinates and combined, not a mapped curve.
- **A cone's corner.** The chart collapses at the apex, so `R`'s
  affine image must be kept off it.
- **A sphere's corner of two curves.** Its curved edges off the axis
  are neither coordinate lines nor harmonic in the chart
  (`curved-presentation-reads-plane-and-cylinder-images-only`). Its corner
  of a coordinate line and a curve is read since 2026-12-22 (below).

The reading is sound on any chart regular over `R` whose edge images
are exact. The cylinder's argument (the PR that landed it) states it
in that form. The guard is `vertex_corner`'s surface match.
Exactness is more than the argument uses. `leaves_line` decides the
curve's copy through `V` leaves into `y > 0` and `x > 0` and stays there
within `R`, and it decides that over the curve's enclosure. An
enclosed-only row (`ChartCurve::is_enclosed_only`, the sphere's stored
rows) holds the true image, so a sign decided over it holds for every
point of the true curve. An enclosure is therefore enough.

## Evidence

Not traced to a refusal. The tour walk holds every body but its
recorded contacts, and the injectivity suite's remaining vertex-alone
refusals are `A`'s wall against `B`'s cap in the tee, where the wall's
corner is two arcs of one ellipse
(`departure-reads-no-curved-corner-off-its-shared-edge`'s second
bullet). The f64 cavity rows that still run out of pairs include tori
(`verbs_shell::the_full_period_torus_shells_solid_and_hollow_alike`,
`shell7_r2_probes`' tori). They were not traced to the cell, and this
corner is one place they could be refusing.

## 2026-11-23 — measured on a cone (`embed/cone-image`)

A cone's corner of a ruling (or a rim's arc) and a section ellipse's
focal image is now read where one of the two is shared
(`reading`'s line arm and `Reading::Curve`). At a vertex the pair shares
alone it is still `Structural`: `vertex_corner` takes a harmonic chart
curve only and says so at its site. Five census tests stop there; they
are listed in `departure-reads-no-curved-corner-off-its-shared-edge`
(2026-11-23).

## Note (2026-12-03, `embedchart/chart-image`, PR 8050)

`ChartCurve::Wall` is gone: `ChartCurve` is now the lifted row, a
spiric wall row among them (`ChartCurve::wall` is its wall view). A row
that is no harmonic one is read in an affine frame through
`ChartCurve::in_frame`'s `Frame2`, an interval combination of the two
axes' boxes and rates, so the wall's chart curve can now be read in the
leaned coordinates by enclosure. Whether that reads this corner is not
checked here; the claim above is unchanged.

## A sphere's circle off the chart's lines (2026-12-03)

`embedchart/sphere-corner` reads a sphere's off-axis circle by its
stored projected row as the curve leaving a parallel or a meridian
(`reading`'s line arm). A sphere's corner at a vertex the pair shares
alone wants the same two-rate reading this row names for the torus:
`vertex_corner` reads a plane's and a cylinder's only.

## Re-measured 2026-12-17 on `bf4bee2c0d` (`embedchart/p2-triage`)

CHANGED. The cone census tests that the row's 2026-11-23 section points
to, through the census door of `embedchart/run-junction-measure-final` `a9195069a8` (clearance.rs and validate.rs only), dev opt-level 1, on `embedchart/p2-triage-measure`, `f64`:

| test | before (exits at the corner) | now |
|---|---|---|
| `a_plane_moved_to_a_cone_apex::a_plane_moved_to_the_apex_band_plans_the_ellipse_it_cuts` | 176, `Budget(Depth)` | 3 E / 0 R |
| `a_plane_near_a_needle_cones_apex::a_needle_cone_cut_off_its_apex_lands_its_closed_forms` | 58 | 17 E / 1 R (`Budget(Pairs)`, `1v3` × `5v1`) |
| `reach_cone_split::an_upright_cone_splits_at_every_pose_through_its_apex_faces` | 80 | 594 E / 0 R |
| `a_cone_apex_meets_a_vertex::two_cones_through_one_apex_build_across_the_pose_families` | in the 5 | 24 E / 8 R |
| `a_cone_apex_meets_a_vertex::two_cones_through_one_apex_cross_along_their_common_rulings` | in the 5 | 7 E / 3 R |

The two-cones refusals include 4 and 2 `Uncertified { Departure }` at a
vertex the pair shares alone (`9v1`, `11v1`, `1v1`). They are not stamped,
so whether they are this row's corner or the apex is not known. The
row's torus and sphere halves still have no witness.

## The sphere's line-and-curve corner (2026-12-22, `embedgate/oblique-trihedron-departure`)

CLOSED for the sphere's corner of a coordinate line and a curve.
`line_quadrant_chart` admits a sphere to `vertex_corner_in`, and
`quadrant` asks `chart_regular` of the quadrant's reach, so a sphere's
quadrant is read only where its reach is decided off the poles. On a
sphere a corner is admitted only where `present_vertex_corner`'s side
test decides it convex (`sphere_admits`), so a reflex or undecided
corner stays unread on that chart, and where no other chart reads it
`unread_corners` types it `Structural`. The witness is the oblique trihedron's fillet
(`work/embedgate/the-oblique-trihedron-fillet-at-the-dual-scalar-is-refused-departure-on-the-merge.md`):
a corner sphere's seam meridian against a general circle, at a vertex it
shares alone with the face it touches.

Still open:
- **A sphere's corner of two curves** (`curves_corner`). `quadrant_chart`
  still admits a plane and a cylinder only, so `curves_corner` does not
  read a sphere. In practice most such corners are read anyway, on the
  pose where one of the two circles is a coordinate line.
- **The torus's and the cone's halves**, as above.
