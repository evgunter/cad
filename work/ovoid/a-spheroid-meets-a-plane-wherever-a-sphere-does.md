---
id: a-spheroid-meets-a-plane-wherever-a-sphere-does
kind: unit
title: A spheroid builds against a plane in every pose that a sphere does: an interior loop, a tangent plane, a second cut
status: closed
opened: 2026-12-26
closed: 2026-12-27
priority: P1
cost: H
parent: an-ovoid-cannot-be-authored
---


Split off `a-plane-cuts-a-spheroid-by-pulling-the-plane-back-through-the-stretch`.
Ev's ruling (PR 7289) is "parity with the sphere at first (plane ×
spheroid exact by pulling the plane back through the stretch; other
curved pairs, blends, offset and shell refuse typed)", so a pose that a
sphere builds against a plane-faced body is a spheroid's to build too.

## What is true when it is done

Each of these builds through the public boolean, at rest, and measures
inside its certified bounds, on a prolate and an oblate spheroid. The unit
sphere builds each today:

- **An interior loop**: a half-space whose plane is parallel to the axis
  and whose section meets no seam. The spheroid is refused with
  `FallbackExtentUnsupported`. The scan (`boolean::ops`'s
  `sphere_extent_scan`) and the cut along a meridian (`apply_cut_ins`,
  `interior_cuts`) read a sphere alone; a spheroid's meridian is an
  ellipse.
- **A tangent plane**, at a pole (refused with `CurvedBooleanUnsupported`)
  and at the equator (`FallbackExtentUnsupported`): a point touch, which
  the support function `√(a²(1 − n_z²) + c²n_z²)` reads exactly.
- **A box edge that nicks the wall** (`EdgeInFace`, `CarrierUnread` when
  it was measured). Whether a conic lies on a spheroid is decided since,
  which may be all that this asks for: measure first. A second cut whose
  plane meets an earlier rim asked for that alone, and builds.

## Traps

- `geom::cover::off_spheroid` bounds the distance from below: right for
  "clear of" and wrong for "on".
- Ask every margin at 100:1 and 1:100 too.
- A box that a spheroid touches on all six faces is refused on the sphere
  as well, so it is not owed here.

Review: **dual**. Difficulty **H**.

## Closed

Every pose above builds at rest and measures inside its bounds, for radii to
a hundred to one either way
(`crates/sweep/tests/a_spheroid_meets_a_plane_wherever_a_sphere_does.rs`).
What each part became:

- **The interior loop.** The section is read on the image in the sphere of
  the lesser radius, which keeps plane sections circles and meridian
  half-planes themselves; the crossings are carried back, and the cut runs on
  the body's own meridian, an ellipse.
- **The tangent plane.** The gap is the plane's distance from the centre less
  the support function, exact in true space, and the touch is off that.
- **The nick.** It built as it stood, but for two readings that a long ratio
  spoiled: the bend beside a pierce is the least radius as far as the charge
  reads it, and not within its own length (`BesideSpheroid::charged_radius`);
  and an edge's departure from a spheroid is read by its height off it
  (`carrier_distance::side_at`).
- **A plane tangent at a needle's tip** also asked for an ellipse's exact rise
  off its tangent (`conic_bend_side`), in place of a bound by the ellipse's
  flattest point.

As on the sphere, a plane that touches the wall on its seam is refused.

Left: `two-pieces-of-one-spheroid-are-not-told-apart`.
