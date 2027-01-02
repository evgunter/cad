---
id: a-plane-cut-aslant-on-a-spheroid-builds-with-its-ellipse-rim
kind: unit
title: A plane cut aslant on a spheroid builds: its ellipse rim is imaged, and a brick crosses the wall
status: closed
opened: 2026-12-26
closed: 2026-12-27
priority: P1
cost: H
parent: an-ovoid-cannot-be-authored
---


Split off `a-plane-cuts-a-spheroid-by-pulling-the-plane-back-through-the-stretch`,
whose "Check first" entry has the measured sequence of refusals. That
unit lands the section, and the cuts whose rim is a parallel.

## What is true when it is done

- **The rim is imaged.** An ellipse, or a circle, of a spheroid that is
  neither a parallel nor a meridian has a certified pcurve on its chart.
  `geom_brep::unprojected` and the wording of
  `PcurveCertifyError::UnsupportedChart` for it go, and
  `an_edge_aslant_on_a_spheroid_is_refused_as_unbuilt` (`sweep`) turns
  into a row that builds.
- **The join and the ring read it**: `KindArm`'s plane-and-wall rows, the
  chord's section (`chord_join::wall_section`, `plane_wall_case`), the
  sector's span (`sectors::section_span`), the plane's trace at a vertex
  (`vertex_section::read_kind`) and the ring's path (`ring_path::Quadric`).
- **Whether a conic lies on a spheroid is decided** (`EdgeInFace`'s
  `CarrierUnread`), which a brick through the whole wall asks for, and a
  conic's crossings of one are read (`curve_face::Door::Spheroid`).
- Through the public boolean, ∪, both ∖ and ∩ of a full prolate and a
  full oblate spheroid build, at rest, and measure inside their certified
  bounds, with a brick across the wall at the equator (off the seam, and
  on it), a brick through the whole wall, and an oblique half-space.
- **A slab flush on a fresh cut's face, and wider than the cut, unites**:
  its ring closes on the spheroid's face.

## Traps

- **The image is read on the sphere of radius `a`** (heights times
  `a/c`, which keeps every azimuth and latitude and makes the ellipse a
  circle). What its envelope bounds there is a length of that sphere: on
  the spheroid it is up to `max(1, c/a)` times as long, and has to be
  scaled by that before it counts.
- **The ring's path is read on the sphere of the lesser radius**, as
  `topo::spheroid_region` reads a side: that map lengthens nothing, so no
  margin read there is more than the body's own.
- **`Shrink::conic` builds its circle from one semi-diameter.** That is
  exact for a true plane section, and off by about `ε·R/r` for an edge that
  is only within the band of one. No such edge is admitted until this unit
  admits it.
- **`geom::cover::off_spheroid` bounds the distance from below**: right
  for "clear of" and wrong for "on", which needs a bound from above.
- **Ask every margin at 100:1 and 1:100 too**, where the reviews of
  PR 11690 found what a milder ratio hides.

## What the prototype showed

With a stand-in at each door, at `f64`, the default tolerance and the
radii (1, 1.5) and (1.5, 1): all of the poses above built and passed
tier 3 except the spheroid less the brick through its wall, which stops at
`EdgeInFace`. The volumes added up. The area was a placeholder: the face
that an aslant rim bounds is measured since
`a-spheroid-face-with-a-hole-has-no-measure` closed. Bring a body with a hole
in its spheroid face to rest at `Interval` too, which no row does.

Review: **dual**. Difficulty **H**.

- 2026-12-27 — The fixtures `stretched_along` (`crates/topo/src/test_support_fixtures.rs`) and `restate_on` (`crates/geom-brep/src/certify.rs`) stand in for this cut in the rows of `crates/sweep/tests/a_cut_spheroids_body_is_measured.rs` (PR 11774). They go when it lands, and those rows cut a spheroid itself: `the-measured-cuts-of-a-spheroid-are-a-stretched-balls`.

## Closed

Every pose above builds at rest and measures inside its bounds, for radii
to a hundred to one either way
(`crates/sweep/tests/a_spheroid_is_cut_aslant_by_a_plane_face.rs`), a
second cut across an earlier rim among them, and a plane whose section
meets no seam of the chart (an interior loop), which a random plane often
is. What each part became:

- The image is the sphere's, its envelope taken to the body's own metres
  (`pcurve_cache::projected`).
- Whether a conic lies on or crosses a spheroid is read on the image in the
  sphere of the lesser radius, whose floor answers for "on"
  (`implicit::conic_spheroid_form`, `curve_face::conic_quadric`).
- A section that leans is the ellipse it is at any lean
  (`geom_brep::plane_spheroid_section`): read as a parallel within the band, it
  was refused off its plane on a wide spheroid.
- A face that no edge of the section crosses is cut first along a meridian,
  as a sphere's is, on the image sphere (`boolean::ops`'s
  `plane_cut_of_spheroid` and `cut_in_along`).
- The curvature beside a cut is the least radius near its vertex and not of
  the whole body (`curvature_arm::spheroid_radius_beside`), which refused
  every cut at 1:100.
- The loops' side is
  `a-spheroid-face-with-an-edge-aslant-has-no-loop-side`.

Left: `a-conics-run-on-a-spheroid-is-read-by-its-chord-alone`, and
`a-spheroid-meets-a-plane-wherever-a-sphere-does`.
