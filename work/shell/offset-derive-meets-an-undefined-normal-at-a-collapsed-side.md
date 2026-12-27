---
id: offset-derive-meets-an-undefined-normal-at-a-collapsed-side
kind: issue
title: the offset door moves a spline wall along its normal, which a collapsed side has none of
status: open
opened: 2026-11-22
priority: P2
cost: M
refs: [a-nurbs-wall-with-a-collapsed-boundary-column-has-no-loop-joint]
---


A lead raised by CHARTTAIL's collapsed-column design fork (design-fork
row 296), filed by the `charttail/collapsed-column` lane and **not
measured**. A loft can now build a NURBS wall with a collapsed boundary
side, where `S_u × S_v` vanishes along the whole side: a loft's pinned
corner (`crates/sweep/tests/pinned_corners_build.rs`). The offset door
moves a spline wall point by point along its own normal.
`crates/topo/src/offset_derive.rs`'s module docs describe the held
boundary rows that way. At the collapsed side that normal is
undefined. What the door does there was not read: it may refuse, take
the limit normal, or produce a wrong point.

## Measured on a wrapped funnel (2026-12-25, LOFTMATCH)

The door refuses, typed, and builds nothing wrong. But a wrapped loft makes
such walls in the most ordinary part: each corner of a square lofted to a
circle is a wall whose side is collapsed at the corner. A 10 m square, a
circle of radius 2 m and 6 m between them, lofted by `wrap`, then shelled
0.1 m with both caps open:

> the shell op refused: a face could not be offset inward: the offset surface
> cannot be fitted: the face's normal is not shown non-zero (margin 0 m, from
> its length 0 m² per unit parameter area over speed 10.000000000000847 m).
> Recourse: split the face clear of any pole, cusp or pinch; if it has none,
> this may indicate a kernel bug worth reporting

A rectangle to an off-axis circle, and a rounded rectangle to a circle, read
the same. A square to a square has no corner and stops later, at the fitted
face's section with its flat neighbour ("There is no way through yet").
So a wrapped funnel cannot be shelled, and the recourse cannot be
followed: the face cannot be split clear of a corner that the loft made, and
nothing is wrong with the kernel's reading. The refusal should name the
corner and say that an offset there is not built yet.

## Fix

Shell or offset a wedge built by
`pinned_corners_build::the_two_section_wedge_builds_as_its_prism`. If
the door does not refuse typed or build correctly, read the
collapsed side from `geom_brep::chart_singularity::singular_points`
and refuse it, naming the side, until an offset of a pole is designed.

## Met by the tour (2026-12-26, DEMOS)

The tour's `duct_adapter` (`demos/tour/src/adapter.rs`), a square duct joined
to a round pipe, is this part. A person writes its wall as the shell of the
solid loft, and it refuses as above at every ε the tour runs at. The scene
pins that (`wall_probe`, run by `demos/tour/tests/adapter.rs`), and goes red
when the shell builds.

A wrapped funnel can still be made hollow, by giving every section its bore as a
hole, and the scene is written so. That wall is another one than a shell's: it is
measured in each section's plane. Square to the surface, the scene's 3 mm is
2.96 mm on the flat triangles, and 3.78 mm at the square end of the corner cones,
where the bore's mitred corner makes the wall √2 times as thick in the section's
plane.
