---
id: a-point-on-a-circles-axis-as-doubles-compute-it-parts-the-lanes-on-a-tilted-frame
kind: issue
title: A point on a circle's axis as doubles compute it parts the lanes on any non-coordinate frame: a C6 structure decision on a direction at its rounding shell is read off the value at f64 and certified at the box
status: open
opened: 2026-12-14
priority: P2
cost: M
---


Found by the review of PR 9222 (`conic/axis-nearest`, CONIC,
2026-12-14). The review's probes are on `conic/review-9222`, under
`analysis/conic/review-9222/`.

**The class.** On a circle whose frame is not a coordinate frame,
`centre + h·axis` formed in doubles stands about `1e-16` off the
axis.

- At `f64`, `Azimuth::is_undirected` reads `false`, since the offset
  has nonzero components. `Curve3::nearest` then names the angle of
  that rounding noise.
- On the zero-width box, the offset's length reaches zero, so it reads
  `Nearest::Every`.

A structure decision on a direction at its rounding shell is read off
the value at a point scalar, and certified for every member at an
enclosure. This is C6 as ratified (`crates/geom-brep/README.md`, "C6 —
Structure is combinatorial and certified for every member").

**Measured by the review**, with the merged change:

- `chart_singularity`, tilted axes: 57 of 480 cases record differently
  at the two lanes (24 on `main`).
- `chart_singularity`, the z-axis: 0 of 480 (10 on `main`).
- `place_on_boundary`: 108 of 900 tilted cases record differently.
- In every one of these the answers agree (Off).

**Where an answer parts.** `sweep` `blend/reach.rs` `foot_on`, on a
tilted trimline circle: `f64` reads a foot at the noise angle, and the
box lane refuses (`Every`). That is an answer against a refusal,
found by inspection and not measured on a built band. No door is known
to build a station point on a trimline circle's axis (see
`work/band/`'s row on that).

**The shape is likely elsewhere.** Any "alike at every scalar" row
built only on `Vec3::unit_z` holds its point exactly on the axis, and
says nothing about a tilted frame. Two examples:

- `geom` `curves::on_carrier::rows::a_point_on_a_circles_axis_is_read_at_a_chosen_parameter_alike_at_every_scalar`
  (PR 9112);
- `a_point_on_a_circles_axis_names_no_nearest_parameter_at_every_scalar`
  (PR 9222).

`geom-brep` `chart_singularity::axis_rows::a_point_on_a_tilted_circles_axis_answers_alike_at_both_lanes`
holds what does hold there: the answer.

**The question for OVOID.** Does parity at a direction's rounding shell
need a change to C6? For example, `f64` would read a rounding band at
a structure decision, where it now reads the exact value. That would be
a change to a ratified decision, so it goes to Ev. Until then the
parity test cannot hold a document whose circles are tilted and whose
points lie on their axes.
