---
id: main-red-two-clearance-rows-beside-a-spline-face-at-the-least-eps
kind: issue
title: Main red at the least ε: two clearance rows beside a spline face's side and corner, at 1.37e-12
status: open
opened: 2026-12-24
priority: P2
---

On main at `b3354a4a25`, in `topo`'s lib tests with every feature, dev build,
`CAD_TOLERANCE_EPS=1.37e-12` (the least ε, `.config/least-eps`):

- `clearance::part_distance::path_rows::a_head_leaving_a_spline_faces_corner_ends_at_its_leave`,
  `crates/topo/src/clearance/path_rows.rs:387`: from (0.1, 0.1) along (1, 1) at
  sine 0.8 the head ends at `1.657e-11` of `1.884e-11`.
- `clearance::part_distance::path_rows::a_rest_that_starts_beside_a_spline_faces_side_clears`,
  `crates/topo/src/clearance/path_rows.rs:1052`: from (0.5, 0.9), 20 ε inside, at
  sine 0.3, `Within { reached: 3.87e-11, stop: Some(Leave) }` and
  `AtBand((1.16e-11, 1.50e-11))`.

Both pass at 1e-9 and 1e-6. The second row pins what it does at ε 1e-12
(`work/embed/a-rest-that-starts-beside-a-spline-faces-side-does-not-clear.md`),
and that pin does not hold at 1.37e-12. The cause was not traced.
