---
id: a-sphere-face-whose-circle-passes-through-a-pole-covers-its-ball
kind: issue
title: A sphere face bounded by a circle through a pole of its chart covers its whole ball: the image that ends on the pole states no rate
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by `boxes/tilted-circle` (`a-ball-cut-tilted-across-its-seam-reads-a-chart-window`).

**What.** A ball cut by a plane through a pole of its chart builds, and its
circle's image ends on that pole (`geom_brep`'s `PoleEnd`).
`Pcurve::rate_box` refuses such an image over every span
(`NoSpeedBound::ThroughSingularSet`), so `topo::cover`'s
`stretches::area_sense` reads no side, and the face covers its whole ball.
A circle that passes the pole by more than its cut needs to build is read.

**The likely shape.** The image's azimuth is the direction of a reduced
radial `g(t) = A·cos + B·sin`, whose rate has one sign and a closed form,
`½(A × B)/|g|²`, bounded off the pole and at it; the latitude's rate is at
most the circle's speed over the radius. So the rate box exists in closed
form, as `speed::pole_azimuth_speed` states its size. The apex end's twin is
`an-apex-images-rate-and-speed-bounds-refuse-through-the-singular-set`.

**Done when** a ball cut through its pole reads a window
(`a_sphere_or_spindle_cover_holds_its_face`), at both sides of the cut.
