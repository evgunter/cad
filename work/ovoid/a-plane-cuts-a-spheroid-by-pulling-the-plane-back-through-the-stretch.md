---
id: a-plane-cuts-a-spheroid-by-pulling-the-plane-back-through-the-stretch
kind: unit
title: A plane cuts a spheroid: the section is the sphere's circle pushed forward through the stretch, and the boolean against a plane-faced body builds
status: closed
opened: 2026-11-22
closed: 2026-12-27
priority: P1
cost: H
parent: an-ovoid-cannot-be-authored
---



Unit 9 of `an-ovoid-cannot-be-authored` (Ev, PR 7289). The ruling:
"parity with the sphere at first (plane × spheroid exact by pulling the
plane back through the stretch; other curved pairs, blends, offset and
shell refuse typed)". The designers: "pull the plane back by the
inverse stretch, cut the sphere, push the circle forward to an
ellipse. Margins are scaled back into true space before they count."
The bar: "is cut by a plane".

## What is true when it is done

- `geom_brep::intersect` has a plane × spheroid section beside
  `plane_sphere_section` (`crates/geom-brep/src/intersect.rs`), built
  by the pull-back: its trilean is the sphere's (`ps_center_gap`'s
  shape), read on a margin in metres of true space, not of the
  un-stretched frame. The section is a `Curve3::Ellipse`, and a
  `Curve3::Circle` where the plane is normal to the axis, decided at
  the band (so it never mints an ellipse with equal semi-axes; ONECOPY's
  `an-ellipse-with-equal-semi-axes-is-a-second-circle` is the general
  defect). A tangent plane is a point, refused as a carrier, as the
  sphere's is. `route`'s `(Plane, Spheroid)` rows flip to implemented.
- The plane's gap to the spheroid is the support function's,
  `√(a²(1 − n_z²) + c²n_z²)` less the plane's distance from the centre,
  exact in metres.
- The sector's face at a vertex reads a spheroid's normal
  (`topo::sector_face`), and the boolean's doors take the line × spheroid
  crossing.
- Through the public boolean, ∪, both ∖ and ∩ of a full spheroid (prolate
  and oblate) build, at rest, and measure inside their certified bounds,
  with a slab square to the axis over a pole and a brick wholly inside.
- A cut whose rim is neither a parallel nor a meridian refuses typed, as
  does every other curved pair against a spheroid.

**Where the rest went** (split 2026-12-26, on the measurement below). The
point-in-solid ray's spheroid arm and the line × spheroid crossing are
PR 11690's, whose final check needs them. The brick across the wall, the
aslant rim and its face's measure are
`a-plane-cut-aslant-on-a-spheroid-builds-with-its-ellipse-rim`. The poses
that a sphere builds beyond those are
`a-spheroid-meets-a-plane-wherever-a-sphere-does`.

- **A corner's wedge is not read from its first direction alone where the profile's arc
  stood off it.** Validation accepts a corner whose two legs cross again within ε of each
  other (`crates/profile/src/meeting.rs`, `read`), and past that crossing the side of the
  one that the other lies on is the reverse. Convex or concave read by directions at the
  vertex can then be wrong for the edge that a revolve makes of it. Try one.

## Check first

Which sphere readers the plane cut reaches. The designers named the
section and nothing below it; the sphere's path through the boolean
went through several doors before it built (`docs/KERNEL-VERBS.md`'s
curved-boolean row records the sequence: the operand gate, then F7, then
`CurvedPierceUnsupported`, then containment). Measure the refusal
sequence on a spheroid against a brick on a scratch branch first and
report it; if a door the sphere passes by a closed form with no affine
composition (a distance, a curvature) is on the path, the unit grows
by that door, and if it grows past H, **stop and report**.

## Rows and ground

- Changes no other row.
- Crosses GERM, SECT and TANG (`intersect.rs`), SECTARMS, SPLICE and
  the join programs (`join.rs`), INSIDE (`sphere_region.rs`), and the
  curve-face lanes. Announce on SECTARMS' and GERM's logs.
- Runs beside units 6, 7 and 8.
- Review: **dual**: a new section class through the boolean, where a
  margin read in the wrong frame is a silent wrong answer. Difficulty
  **H**.

- 2026-12-24 — Two facts from the spheroid kind (PR 10328), true off the surface, that this unit meets:
  - **The residual's size is no distance.** At the band it is the distance `δ` to first order. Farther outside it is between `δ/(a/c + c/a)` and `δ`. Farther inside it is at least `δ`, so as a clearance it is on the unsafe side.
  - **The inverse is no foot.** A point `δ` off the surface reads the place on its ray from the centre, up to `(a/c + c/a)/2 · δ` from it: 5δ at 10:1. So a point within ε can read a place outside ε. The azimuth is exact. A door that needs a foot brings its own.

- 2026-12-26 — What is owed for an edge aslant on a spheroid (PR 11690), now by `a-plane-cut-aslant-on-a-spheroid-builds-with-its-ellipse-rim`:
  - **Such an edge has no pcurve.** The rim of a cut that is neither a parallel nor a meridian is refused by `PcurveCertifyError::UnsupportedChart`, whose words are that only those two are imaged yet and that the geometry is valid. `an_edge_aslant_on_a_spheroid_is_refused_as_unbuilt` (`sweep`) holds it. The body of an oblique cut is not at rest until its rim is imaged, so this unit brings the image, and turns that row into one that builds. `geom_brep::unprojected` goes then.
  - **The point-in-face door is built.** `topo::spheroid_region` reads a face bounded by any plane sections, aslant ones too, so "containment of a trimmed spheroid face" is owed nothing.

- 2026-12-26 — **"Check first", measured** on an unpushed prototype over 5a2f057e081, through the public ∪, ∖ (both orders) and ∩, on spheroids of radii (1, 1.5) and (1.5, 1), at `f64` and the default tolerance. Every arm in it was a stand-in: it shows which doors a pose reaches, and not that a margin is right. With all of them in, the three bricks and an oblique half-space built and passed tier 3, their volumes adding up. The refusals, in the order that they came:
  - *Every brick that is not clear of the spheroid*: the operand gate (`CurvedPairUnsupported`), which asks for the section and its routes.
  - *Wholly inside*: the point-in-solid ray (`KindUnsupported`), then built.
  - *Slab over a pole*: the sector's face at a vertex (`CurvedBooleanUnsupported`, `sector_face`), then built. Its rim is a parallel, which is imaged and measured already.
  - *Across the wall at the equator*: the line's crossing (`CurvedPierceUnsupported`), the sector's face, the join's kind arm and the chord's section, then the aslant rim's image (`NoGeneralLane`), then its measure (`KindUnbuilt`). A brick off the seam also meets the ring's path (`CurvedBooleanUnsupported`, `ring_path`).
  - *An oblique half-space*: the sector's face, the image, the measure.
  - *Not reached by the three bricks, and refused still*: a plane parallel to the axis whose section meets no seam (`FallbackExtentUnsupported`, the interior loop's cut-in); a second cut whose plane meets an earlier rim, and a box edge nicking the wall (`EdgeInFace`, `CarrierUnread`); a plane tangent at a pole (`CurvedBooleanUnsupported`) and at the equator (`FallbackExtentUnsupported`). The unit sphere builds each of these.
  - **The measure has no closed form to compose.** An aslant face's volume is its sphere face's times `c/a`; its area is an elliptic integral, and the prototype's was a placeholder. It needs a certified quadrature.

- 2026-12-26 — **A brick through the whole wall**, on the same prototype: ∪, ∩ and the brick less the spheroid build. Of these ∪ leaves the spheroid a face with two holes, whose volume the sphere's reader gives times `c/a`, and whose area is the same quadrature summed over its loops. The spheroid less the brick is refused by `EdgeInFace` (`CarrierUnread`), for a rim asked against the spheroid that it lies on: so whether a conic lies on a spheroid is a door of the through hole, and not only of a second cut. The unit sphere builds all four.

## Closed

`geom_brep::intersect::plane_spheroid_section` cuts it, and a slab over a
pole and a brick inside or clear build under every op at ratios to a
hundred to one either way (`crates/sweep/tests/a_spheroid_is_cut_by_a_plane_face.rs`).
The section is computed from the support function and not by the pull-back:
the ellipse is the same, and each margin is a length of the body from the
start. The line's crossing, whose depth on the sphere falls short of the
body's, is read below the tangent plane
(`curve_face::pose::line_spheroid_read`). What is left is
`a-plane-cut-aslant-on-a-spheroid-builds-with-its-ellipse-rim`,
`a-spheroid-meets-a-plane-wherever-a-sphere-does` and
`a-thin-cap-is-refused-at-the-finest-tolerance`. A slab flush on a fresh cut
and wider than it is refused, typed, until the first of them lands: its ring
runs on the spheroid's face.
