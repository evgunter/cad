---
id: a-sphere-cut-in-refuses-a-sphere-face-with-a-boundary-edge-that-is-not-a-circle
kind: issue
title: ops::apply_cut_ins refuses a sphere face whose boundary holds an edge that is not a circle, so a sphere cut by a cylinder or cone refuses its cut-in
status: closed
closed: 2026-12-26
pr: 11525
opened: 2026-10-28
priority: P1
cost: M
branch: splitdoor/sphere-cut-in-splines
---


Found on review of PR 5940 (`splitdoor/tilted-plug-rosters`), a
lines-and-circles roster its sweep missed: the sweep grepped `match`
arms on `Curve3::Line`/`Circle` and one-line `let … else` on them, and
this site is a `let geom::Curve3::Circle { .. } = … else` spread over
several lines in `crates/topo/src/boolean/ops.rs`.

## What

`ops::apply_cut_ins` cuts a sphere face along a meridian half-plane of
its chart, reading every boundary arc's crossings with the meridian's
plane through `circle_roots::first_harmonic_roots`
(`FirstHarmonic::circle_off_plane`). A boundary edge whose carrier is
not a circle refuses `FallbackExtentUnsupported { what: "a boundary
edge of the sphere face is not a circle" }`. A plane meets a sphere in
a circle, but a cylinder, cone or torus does not: a sphere face trimmed
by a bore (a ball with a hole drilled through it) holds a quartic edge,
and any cut-in on that face refuses. Not driven to a body here.

## Direction

The cut needs each boundary arc's crossings with one plane. For a
conic, that is the conic–plane meeting `geom_brep::curve_face::plane_crossing::plane_crossing_lane`
already reads (`ConicPlaneMeet`); for a spline or spiric, the crossing
layer's own plane rung. Build the fixture first (a sphere face bounded
by a cylinder section, taking a cut-in), then route the roots by kind.

## Measured (2026-10-29, at `26202d6f`)

The refusal is not reachable through the public doors today: no
at-rest body holds a sphere face with a non-circle edge, because the
result gate refuses the drilled ball before any cut-in is asked.

Fixture: the unit ball (`sweep::test_support::ball_poled_y`, seams in
`z = 0`) less a radius-0.15 bore, then a slab 0.985 from the centre
toward latitude 10° at azimuth π/2 (the banded-ball cut-in of
`snowman.rs`). The subtract that drills the ball refuses at ε 1e-6,
1e-9 and 1e-12 alike:

- bore along `z` through `(0.4, −0.4)`, its holes rings of the
  half-bands: `ResultInvalid { [VolumeUncomputable { source:
  RingOnCurvedFace { face } }] }`, raised by
  `topo::props::face_flux_about`'s ring gate;
- bore along `x` through `(y, z) = (−0.4, 0)`, across both seams:
  `ResultInvalid { [VolumeUncomputable { source: Face { source:
  QuadratureUnsupported { what: "curved-cut face half-edge carries a
  pcurve with no harmonic form on an analytic chart …" } } }] }`,
  raised by `topo::props::quad_lane` (the projected-image arm).

A conic on a sphere is a circle, so the conic route the direction
names adds nothing a sphere face can hold; every non-circle edge on a
sphere is a spline or spiric section whose pcurve is a projected or
fitted image, and `quad_lane` refuses a sphere chart outright ("conic
trim on a cone/sphere/torus chart"). An off-axis cone or torus bore is
the same class. The cut-in is therefore downstream of
`work/spiricarm/a-projected-boundary-on-an-analytic-chart-has-no-volume-lane.md`
(the sphere lane and its rings). `sphere_region::sphere_face_region` admits
circles only by the same roster (`None` on any other edge, read as
`unread()` in `apply_cut_ins`' piece choice), so a fix here needs that
reader too.

## Parked (2026-10-29)

Park this behind SPIRICARM's `a-projected-boundary-on-an-analytic-chart-has-no-volume-lane`, per the measurement above. Every non-circle edge a sphere face can hold carries a projected or fitted pcurve. The drilled ball that would take the cut-in refuses earlier, at `props`' volume gate, so a routing fix here has no fixture that can reach it at tier 3. When the blocker lands, this row owes both the roots routing in `apply_cut_ins` and widening `sphere_region::sphere_face_region` past its circle roster. (SPLITDOOR orchestrator)

Unparked 2026-11-04: the blocker closed in SPIRICARM's PR 6509, and a sphere face bounded by a chord now passes `props`' volume gate. `sphere_region::sphere_face_region`'s circle roster now also stops point_in_solid on such a face (`work/inside/point-in-solid-refuses-a-sphere-face-bounded-by-a-spline-chord.md`, P0), so widening it serves both rows.

## Closed (2026-12-26)

Re-measured at `2c82a2e54`: a ball drilled by a cylinder, a cone or a torus
builds, and so does what each keeps of a ball. A slab whose section lay
inside either sphere face refused every op, in both orders, at the circle
roster.

`apply_cut_ins` now reads a spline edge across the meridian's plane as it
reads a circle's, by the curve × face table
(`geom_brep::curve_pair::on_surface::OnSurface::across`), and splits the
edge at the crossing's stored parameter
(`geom_brep::curve_face::Place::stored`). A slab, a second ball and the side of a rod build at their volumes in every
op and order (`a_cut_in_runs_to_a_spline_edge_of_its_sphere_face`).

Three refusals stand beside it, none about an edge's kind:

- a meridian that runs from one loop of the face to another:
  `a-sphere-cut-in-refuses-where-its-meridian-runs-between-two-loops-of-the-face`;
- a hole's mouth that is a ring of the face and lies beyond the cut
  (`SectionLoopMixed`):
  `work/orbit/a-sphere-cut-ins-meridian-mef-leaves-the-faces-rings-in-the-old-lune.md`;
- a small ring, whose winding the volume does not decide at its first
  round:
  `work/quad/a-ring-undecided-at-a-windows-last-round-refuses-a-sign-walk.md`.
