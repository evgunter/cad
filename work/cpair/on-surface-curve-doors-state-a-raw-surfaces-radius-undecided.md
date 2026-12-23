---
id: on-surface-curve-doors-state-a-raw-surfaces-radius-undecided
kind: issue
title: SurfaceCurve::parallel, meridian, great_circle and about state a circle at a raw surface's radius with no decision, and panic on a surface outside its convention
status: closed
pr: 8072
opened: 2026-11-23
closed: 2026-12-03
priority: P2
cost: M
design: true
---


Filed by GERM's `germ/conic-constructions-audit` lane (2026-11-23), from
`work/germ/conic-constructions-from-computed-sizes-unaudited.md`.

## Measured

`geom_brep::curve_pair::SurfaceCurve`'s doors take a `Charted` surface,
which is any `geom::Surface` (`Charted::record`, `Charted::held`), and
mint through one private `SurfaceCurve::circle` that hands its radius to
`geom::Circle::new`, which panics on a radius that is negative or not
finite. `ChartInverse::of` (`crates/geom/src/chart_point.rs`) copies the
radii as stored and refuses only a spline. A surface's radii are public
fields, positive by convention and unchecked (`crates/geom/src/surfaces.rs`);
tier 3 admits the tube and the plain radius at rest and never the major
radius. By reading, each of these panics:

- `SurfaceCurve::parallel` on `Surface::Cylinder { radius: -1.0, .. }`;
- `parallel` on `Surface::Torus { major_radius: 1.0, minor_radius: 2.0, .. }`
  at `v = π` (`major + minor·cos v = −1`);
- `meridian` or `great_circle` on a sphere of radius `−1` or NaN;
- `about` on a sphere of radius `0` (a zero vector normalized).

`topo` reaches `parallel` on a torus, `meridian` on a torus,
`great_circle` and `about` behind its own rows
(`geom::require_ring_torus` in `torus_region.rs`,
`bool_sphere_region_arm` and `bool_sphere_region_parallel` in
`sphere_region.rs`). It reaches `parallel` on a cylinder
(`ruled_region.rs`) and `meridian` on a sphere (`boolean/ops.rs`,
`cut_in`) on the body's tier-3 standing alone.

## What a fix has to supply

Whether these doors decide the radius they state, or take only a
surface something has admitted: the class is
`work/germ/no-sign-decision-gives-a-conic-a-finite-size.md`'s, and
`work/sect/section-arms-off-the-value-read-radii-unguarded.md` is the
same question at the section arms.


## Closed (GERM `[sizes]` S5, `germ/sizes-s5`)

The doors' one circle mint, `SurfaceCurve::circle`, mints the radius
through the one mint (`geom_core::Size::new`) and then decides the
frame (`on_surface_circle_frame`). Every door's radius is a magnitude
(a held size, an absolute value, a norm, a ring torus's `R + r·cos v`
positive by its ring) but a spindle sheet's parallel `R + r·cos v`,
whose pose the parallel door decides first over
`r` (a sheet holds `|R| ≤ r`) at the rounding band (`on_surface_parallel_radius`): in
the band it is a sheet apex's point circle, unsettled it escalates.
A radius exactly zero (a cone's apex) is the point circle
(`FamilyRefusal::PointCircle`); one past the range, not a number, or
decided negative (past a sheet's apex, off the sheet) is the new
`FamilyRefusal::Size`, typed, never a panic. Every surface those doors
read now holds its radii as witnesses (S3a's `Radius`, S3b's
`RingTorus`, S3c's sheet), so the negative or NaN surface radii this
row measured can no longer be built. The cone's band question stays
the cone lever's
(`work/germ/a-cones-half-angle-band-has-no-lever-where-the-surface-is-minted.md`).
Rows, in `geom-brep`'s `curve_pair::on_surface::tests`:
`each_doors_circle_past_the_range_refuses_at_its_size` (each door past
the range: the parallel and the circle about a pole at their size, the
meridian and the great circle, which hold the surface's size, at their
seam), `a_parallel_at_the_cones_apex_is_a_point_circle` (the zero arm)
and `a_sheets_parallel_at_its_apex_is_its_point` (a spindle's apex and
a lemon's past it: the point, the escalation, and the negative size).
