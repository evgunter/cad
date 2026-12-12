---
id: axial-door-plane-equations-are-read-from-the-world-origin
kind: issue
title: offset_axial's axis-parallel plane constraints carry c = n·origin from the world origin, and its azimuth solve and residuals cancel |p|-sized terms
status: open
opened: 2026-12-10
priority: P3
cost: M
refs: [8885]
---


Found in the review of PR 8885, which anchored the planar corner solve
(`offset_together::solve_planar_corner`) and `geom_brep::intersect`'s
`plane_plane_section` at a nearby point. The axial door's own
axis-parallel planes are still `(m, c)` with `c` measured from the world
origin, so every reader of them carries `u·|p|` of rounding against a
quantity of the body's size. All sites are in `crates/topo/src/offset_axial.rs`:

- **The constraint's mint** (`Constraint::AxisParallel { m: n, c:
  n.dot(vec_of(origin)) }`, in `classify`): `c` is
  `|origin|`-sized.
- **The one-plane azimuth solve** (`solve_corner`'s `[(m, c)]` arm):
  `rhs = c - m.dot(vec_of(frame.axis.origin)) - m.dot(dir) * h` is a
  cancelling difference of two `|p|`-sized terms. Anchored at the axis
  origin, it would be `m · (q − axis.origin) − m·dir·h`, with the plane's
  point `q` held instead of `c`.
- **The residuals**: the azimuth residual after the one-plane solve
  (`gap = m.dot(vec_of(p)) - c`), the two-plane residual loop
  (`for (m, c) in [(m0, c0), (m1, c1)]`), and `cut_away`'s
  `(m.dot(vec_of(point)) - c) * out`. Each is a difference of two
  `|p|`-sized terms decided against the band, so far from the origin
  each reads `u·|p|` of noise as a gap.

What is owed: carry each constraint as `(m, a point of the plane)`, as
`MovedPlane` now does in `offset_together.rs`. Read every right-hand
side and residual as `m · (x − q)` against the frame's axis origin or
the corner. Then add a row that offsets an axial body placed far from
the origin and asserts that it builds identically to the same body at
the origin, up to the translation.
