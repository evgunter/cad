---
id: a-spheroid-meets-a-plane-wherever-a-sphere-does
kind: unit
title: A spheroid builds against a plane in every pose that a sphere does: an interior loop, a tangent plane, a second cut
status: parked
opened: 2026-12-26
priority: P1
cost: H
parent: an-ovoid-cannot-be-authored
blocked_on: [a-plane-cut-aslant-on-a-spheroid-builds-with-its-ellipse-rim]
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
- **A second cut whose plane meets an earlier rim**, and **a box edge that
  nicks the wall** (both `EdgeInFace`, `CarrierUnread`). The unit that this
  one waits on decides whether a conic lies on a spheroid, which may be all
  that these ask for: measure first.

## Traps

- `geom::cover::off_spheroid` bounds the distance from below: right for
  "clear of" and wrong for "on".
- Ask every margin at 100:1 and 1:100 too.
- A box that a spheroid touches on all six faces is refused on the sphere
  as well, so it is not owed here.

Review: **dual**. Difficulty **H**.
