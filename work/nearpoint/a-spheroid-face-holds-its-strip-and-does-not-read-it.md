---
id: a-spheroid-face-holds-its-strip-and-does-not-read-it
kind: issue
title: A spheroid face's closed form is widened by the most its strip can be, and reads no strip
status: open
opened: 2027-01-02
priority: P3
cost: M
---

## What

`[geom-brep.face-anchored.strip]` (`crates/geom-brep/README.md`) says what a
face is when its stored boundary stands off its surface: the surface out to
the boundary's feet, and the strip that joins the two. A spheroid's closed
form reads neither part where an edge stands off. It reads the circle of its
sphere that the edge's image comes to (`props/curved/spheroid/carried.rs`,
`Round::of`), and an enclosure is widened by the most that the difference can
move the area and the flux (`Stretch::slack`), to the first order as to the
second.

So an enclosure holds the one real, and is as wide as the band times the
boundary's length. At `f64` the reading is off that real by up to as much.

## What bears on it

- The sphere's own face reads its strip with no widening but the second
  order, since the rays from the centre are the feet's. On a spheroid they
  are not: a point's foot is off its ray by the ratio of the radii.
- The clause lets a form carry the boundary another way where the carrying is
  never more oblique than 45° to the normal. The stretch of the sphere's rays
  is within that while `c/a` is between `√2 − 1` and `√2 + 1`. There the
  flux is the sphere's, times `c/a`.
- The area is the harder part. Along a meridian the strip's share is
  `∫w·h dt`, an elliptic integral.

## Done when

The closed form reads the strip's first order, so `Stretch::slack` holds the
second alone; or this row says why the widening stays, and the clause says so.

Split from `a-sphere-face-whose-boundary-stands-off-its-sphere-has-two-readings`,
which covered both kinds.
