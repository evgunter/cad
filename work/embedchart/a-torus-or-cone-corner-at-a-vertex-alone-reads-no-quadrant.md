---
id: a-torus-or-cone-corner-at-a-vertex-alone-reads-no-quadrant
kind: issue
title: At a vertex the pair shares alone, a torus's corner of a parallel and a wall image, and any corner of two curves off a plane or a cylinder (a spline's included) still read Structural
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
- **The torus's and the cone's halves**, as below.

## 2026-12-23: a cone's line corner and a torus's beside a section's row are read (`embedgate/cone-corner-alone`)

`vertex_corner_in` admits a cone's and a ring torus's chart
(`line_quadrant_chart`, which has the argument). On a cone the curve is a
section's focal image, a harmonic one, or a row read by its enclosures
(`beside_a_line`), and the quadrant's reach is decided off the apex row
(`chart_regular`, asked in `quadrant`). On a torus the curve is a row read
by its enclosures: a section's projected row, a fitted one, or a spiric's
image on its cutting plane.

Read on bodies: every refusal of
`a_box_face_moved_within_eps_of_a_virtual_apex_builds_every_op` at the
landing gate was the cone's corner, and `two_cones_through_one_apex_…` and
`a_cone_face_met_on_its_axis_meshes_at_every_delta` each lose some.

**Still `Structural`:**
- a torus's parallel against a spiric's wall image, its row on the torus;
- a corner of two curves on a cone, a sphere, a torus or a spline
  (`curves_corner`);
- a reflex corner on a cone, a torus or a spline, and one straight to the
  band, neither of which a quadrant holds.

## 2026-12-25: a spline wall's line corner is read, and its corner of two curves is not (`embedsmooth/loft-vertex`, PR 11171)

`line_quadrant_chart` admits a spline chart, so a coordinate line against a row
is a quadrant there. That is where a cut meets a loft's section. A spline
wall's corner of **two** rows, as where two cuts meet on one wall, is
`curves_corner`'s, which reads a plane and a cylinder alone, so at a vertex the
pair shares alone it is `Structural` in every cell. No body was found that
reaches it. `curves_corner` takes two harmonic chart curves, and a cut's row on
a spline is not one, so reading it wants the enclosures that `beside_a_line`'s
rows are read by, on both legs.

## Read 2026-12-26 (nothing run)

The 2026-12-23 "Still `Structural`" list against current main
(`crates/topo/src/injective.rs`): `line_quadrant_chart` admits a plane, a
cylinder, a cone, a torus and a spline, and no sphere, so a sphere's corner is
still unread here even with a line. `curves_corner` still asks `quadrant_chart`,
a plane or a cylinder, and filters both legs to harmonic chart curves.
`beside_a_line` does not take a spiric's wall image, so a parallel against one
is still unread. So the list stands, item for item, for those three.
