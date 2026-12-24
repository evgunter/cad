---
id: an-interval-conic-mapped-from-a-skewed-frame-takes-the-polar-factor-so-is-another-curve
kind: issue
title: Frame::map_scalar from f64 to Interval takes the polar factor, so an Interval conic on an admitted skewed frame states another curve
status: open
opened: 2026-12-13
priority: P2
cost: M
---


`geom::Frame::map_scalar` (`crates/geom/src/frame.rs:274`), lifting an
`f64` frame to `Interval`, takes the frame's polar factor rather than
its stated directions. On a frame `Frame::admitted` accepts with its
seam leaning off square (up to `32u` toward its axis), the `Interval`
conic so lifted is not the curve the `f64` conic's stored numbers state:
review 9150 r2 measured the two apart by `3.55e-6 m` at `a = 1e9` on a
`32u` lean (`conic/review-9150-r2`, `analysis/review-9150-r2/`,
`probe_height_skew.out`). Every `Interval` reading of such a conic
(`Curve3::map_scalar`, `crates/geom/src/scalar_lift.rs:166`, and the
certificates that enclose through it) therefore encloses another curve.

Since PR 9150's fix pass, `geom::Position::height` reads its pair off
the stated directions (`polynomial.rs`, `Position::height`), so the
`f64` polynomial is the stated curve's on such a frame; the `Interval`
lift is the reading left on the square one.

What is owed: the lift carries the stated directions (as the `f64`
reading does), or the admission refuses a frame whose polar factor
moves its conic past what the `Interval` reading's enclosure carries.
