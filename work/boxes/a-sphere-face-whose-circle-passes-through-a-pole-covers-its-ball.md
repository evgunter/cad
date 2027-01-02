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

## Read 2026-12-26 (nothing run)

Three places in the code stand between this and a window, not one:

- `stretches::is_rated` (`crates/topo/src/cover/stretches.rs`) drops a
  projected image with a `pole()` before `rate_box` is asked, so that arm
  goes too.
- `ProjectedImage::rate_box` (`crates/geom-brep/src/pcurve_cache/projected.rs`)
  refuses on `self.pole.is_some()` before it looks at the span, so a stretch
  far from the pole refuses as well. Answering only off the pole would not be
  enough: `Stretch::slack` is `None` without a rate, and the stretch ending on
  the pole has none however finely it is cut. The rate is needed at the pole.
- `speed::pole_azimuth_speed` is written over `f64` and returns a magnitude,
  while `rate_box` is generic and needs a signed range. It gets `A` and `B`
  from `PoleEnd::half_angle_pair`, and refuses where their cross product's
  enclosure holds zero (a meridian), so a signed form would refuse there too.

## Since the window asks `chart_side` (2027-01-02)

The side is now read at a point clear of every edge (`spline_trim::chart_side`),
which asks no rate of the image, so the first of the three places above no
longer stands between such a face and a window. A face with one corner at each
pole reads as what its loops enclose under either bit. What is left is the
image's rate, for a tighter window and a cheaper reading.
