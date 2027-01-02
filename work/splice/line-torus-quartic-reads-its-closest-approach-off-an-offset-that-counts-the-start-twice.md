---
id: line-torus-quartic-reads-its-closest-approach-off-an-offset-that-counts-the-start-twice
kind: issue
title: LineTorusQuartic::of reads the ray's closest approach to the torus centre off w0 − d·(w0·d), which over a box counts the start twice
status: closed
opened: 2026-11-28
priority: P2
cost: E
closed: 2027-01-02
pr: 12486
---


Found by the review of `boxfinish/wall-roots` (PR 7724), which fixed
the same class for the line × wall, × sphere and × cone quadratics in
`crates/geom-brep/src/curve_face/line_quadric.rs` (`Moved::nearest` and
`Moved::along`). This is read from the code, not measured on a fixture.

`geom_brep::curve_face::line_quadric::LineTorusQuartic::of`, the ray's
torus arm (`line_torus_roots`): `shift = w0·d`, `perp = w0 − d·shift`,
`m = |perp|²` and `n = perp·â`. With `d` unit, each is a known function
of `w0` that reads it once:
- `m = |w0 × d|²`, the line's distance from the centre, squared;
- `n = w0·(â − d·e)`, with `e = d·â`.

Spelled through `perp`, `w0` enters twice, once directly and once
through `shift`. Over a box (the ray's start moving with the box, as a
hole's aimed ray's does) that cancellation is lost:
- `m` and `n` read the box's width several times over;
- through them, `p`, `q̂` and `s` and the quartic's certified count do
  too.

The wall's `c` before PR 7724 read `[-1.4e-6, 4.0e-4]` against a true
`−1.4e-6` for a start the box moved along the line by ±1 cm (that PR's
`nearest_rows::the_nearest_points_c_is_the_lines_distance_over_the_box`).
The torus's `m` has the same shape. There is no run clamp here, so the
single-read form is exact in every regime. At `f64` it changes the bits
by rounding: say what moved, as PR 7724 did for the wall.

## Closed 2027-01-02

A line's crossings of a torus are now read on the line's own distance to the
tube (`crates/geom-brep/src/curve_face/torus_turns.rs`): the places where it
turns, three at most, and the side of the tube at each, a decided length. No
quartic is formed.
`LineTorusQuartic` is gone.
