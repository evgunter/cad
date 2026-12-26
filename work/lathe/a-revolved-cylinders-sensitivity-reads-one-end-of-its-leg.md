---
id: a-revolved-cylinders-sensitivity-reads-one-end-of-its-leg
kind: issue
title: A revolved cylinder's radius carries only its first end's derivative, so a sensitivity to the other end misses half
status: open
opened: 2026-12-23
priority: P3
cost: M
---

Found by two designers of `a-revolves-wall-classification-is-no-door-row`
(COINCIDE), by reading; not run.

`crates/sweep/src/revolve/axis.rs` `classify_segment` builds
`WallKind::Cylinder { radius: va.radius }` where a leg's two ends read
one distance from the axis, so at a dual scalar the cylinder's radius
holds the first end's tangent alone. Let a wall of height `h` run from
radius `a` to radius `b`, equal in value. The volume under it is
`π h (a² + ab + b²)/3`, whose derivative by each of `a` and `b` is
`π h a` at `a = b`; read off the cylinder it is `2π h a` by the first end
and `0` by the second, except as the rims' own radii enter.

Check first with a dual volume of such a wall, seeded at each end in
turn, against that formula. A plane annulus (`LineAxial`) holds its first
end's height the same way, and a sphere (`ArcCenter`) drops the centre's
distance from the axis.

2026-12-24, from OVOID: `geom_core::Decide::slope_resting_on(gap)` makes a
form's slopes unknown along what opens the gap that it was taken on, with
every value and verdict unmoved. Handed the signed difference of the two
ends' radii it would turn this silent half into an unknown slope. No caller
of `resting_on` here uses it.
