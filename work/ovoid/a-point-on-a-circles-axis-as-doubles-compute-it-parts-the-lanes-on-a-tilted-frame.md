---
id: a-point-on-a-circles-axis-as-doubles-compute-it-parts-the-lanes-on-a-tilted-frame
kind: issue
title: A point on a circle's axis as doubles compute it parts the lanes on any non-coordinate frame, and at the subnormal floor: a direction's zero test at its rounding shell is read off the value at f64 and certified at the box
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
- On the zero-width box, both components of the offset reach zero, so
  it reads `Nearest::Every`.

A direction's zero test is read off the values at a point scalar, and
certified for every member at an enclosure. That is C6's principle
applied to a direction's zero test, not C6's letter
(`crates/geom-brep/README.md`, "C6 — Structure is combinatorial and
certified for every member" is about a carrier's combinatorial
structure).

**Measured by the review**, with the merged change:

- `chart_singularity`, tilted axes: 57 of 480 cases record differently
  at the two lanes (24 on `main`).
- `chart_singularity`, the z-axis: 0 of 480 (10 on `main`).
- `place_on_boundary`: 108 of 900 cases record differently, all on the
  tilted frame (450 of the 900 were tilted).
- In every one of these the answers agree (Off).

**A second member: the subnormal floor (2026-12-14, CONIC lane).** On
a coordinate frame, a point `ρ = 5e-324` beside a circle's axis is
directed at `f64` and undirected on its zero-width box. The circle's
azimuth scales the offset by its radius (`3·5e-324` for `r = 3`). The
box's outward rounding of that product reaches zero (`[0, 3.5e-323]`),
while `f64`'s nearest rounding does not. So `f64` reads the angle and
the box reads every point, with the distance in its clearance.

`ρ = 1e-300` agrees at both lanes. The test reads each component
(`Azimuth::is_undirected`), and squares no longer underflow it. The row
`geom` `on_carrier::rows::a_direction_whose_squares_underflow_still_has_an_angle`
holds both.

Through the same scaling, an off-axis offset whose product with the
radius rounds to zero at `f64` (below about `2.5e-324`) reads every
point at both lanes. `Size` admits any positive finite radius, and no
at-rest check sets a floor on a circle edge's radius, so this is
reachable in principle at a subnormal offset.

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

`geom-brep` `chart_singularity::axis_rows::a_point_on_a_tilted_circles_axis_reads_alike_at_both_lanes`
holds the record too, at the one reader that is cured.

**The question for OVOID.** Does parity at a direction's rounding shell
need a change to C6? For example, `f64` would read a rounding band at
a structure decision, where it now reads the exact value. That would be
a change to a ratified decision, so it goes to Ev. Until then the
parity test cannot hold a document whose circles are tilted and whose
points lie on their axes.

## 2026-12-27: a document that it refuses (BOXFINISH)

A half ball on a rod, turned about (1, 2, 3), is refused at every width by the first reader above.
BOXFINISH takes that reader:
`work/boxfinish/a-ball-on-a-rod-turned-off-the-axes-is-refused-for-where-its-pole-stands-against-the-rim.md`.
The question of C6 and `foot_on` stay here.
