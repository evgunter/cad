---
id: a-carrier-over-a-chart-window-has-two-homes
kind: issue
title: A carrier over a chart window is built in two homes (topo's face_cover_in torus arm and geom's Surface::cover_over; Cover::ruled beside slab, frustum and wall), and ruled's whole-turn meet doubles its arc work
status: open
opened: 2026-12-10
priority: P4
cost: M
refs: [a-curved-cells-support-along-a-direction-loses-its-cancellation-off-the-axes, 8643]
---


Found by PR 8643's review (`embed/framed-support`). A style item; nothing
reads wrong.

- **Two homes for "a carrier over a chart window".** `topo`'s
  `face_cover_in` (`crates/topo/src/cover.rs`, its `Surface::Torus` arm)
  builds a torus face's chart window as `Cover::patch` itself, and
  `geom`'s `Surface::cover_over` (`crates/geom/src/cover/readings.rs`)
  builds every analytic carrier's rectangle with the same constructors.
  One reading should build the window and the other call it. The
  spindle arm of `face_cover_in` reads no window at all, though
  `Cover::patch` holds a sheet's rectangle.
- **`Cover::ruled` beside `slab`, `frustum` and `wall`**
  (`crates/geom/src/cover.rs`): a cylinder's or a cone's surface over an
  azimuth window is a fourth construction of the same carriers. Say
  whether they fold into one.
- **`ruled`'s whole-turn meet doubles its arc work**: each iso-`v` arc is
  met with its own whole turn (`piece(u).meet(piece([0, τ]))`), so over a
  window that is already a whole turn every read is taken twice.

## Since `boxes/one-chart-window` (2026-12-23)

The spindle and sphere arms of `face_cover_in` read a window too, and the
three arms share one builder, `cover::window_cover`. It is not
`Surface::cover_over`: a face's window is a rectangle met with the caps
about each pole it reaches, and it may name one channel alone, where
`cover_over` takes a rectangle of `f64` ranges.
