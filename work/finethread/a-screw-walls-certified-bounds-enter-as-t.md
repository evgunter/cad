---
id: a-screw-walls-certified-bounds-enter-as-t
kind: issue
title: What is certified over a screw's wall is an f64 bound, and five sites enter it as a T
status: open
opened: 2026-12-26
priority: P2
cost: M
---

`crates/geom-core/README.md`'s DL5.2 says that a bound is decided at `f64`
or is an allowance of a margin, and never becomes a `T`. What a screw's
wall is read for off its one section is certified in `f64`, and five sites
enter it by `Real::from_f64`:

- `crates/geom-brep/src/pcurve_cache.rs` `approx_stretch_bounds` (two): the
  most that a wall's partials are, for the `SupSpeed<T>` that
  `chart_stretch_sup` answers for every chart.
- `chart_stretch_inf` in the same file: the least that they and the area
  element are, for `ChartStretchInf<T>`.
- `crates/geom-brep/src/screw_contact.rs` `proved`: the most that the sine
  between two walls is along a strut, for `touch`, whose other callers have
  a measured sine at `T`.
- `crates/geom-brep/src/screw_stand.rs` `Standing::bound`: the wall's least
  and greatest distance from its axis, how far its points stand off their
  rows' heights, and the end of its chart, for the room that is left between
  the wall and a plane or a cylinder.

No wrong answer is known. At a symbolic scalar each reads as a constant of
the model, which a bound is not.

## Done when

`chart_stretch_sup` and `chart_stretch_inf` answer bounds as bounds (as
`SupSpeedEnds` does), and `touch` takes a certified sine as one, or DL5.2
says why these may enter.
