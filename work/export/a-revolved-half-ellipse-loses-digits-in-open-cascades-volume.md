---
id: a-revolved-half-ellipse-loses-digits-in-open-cascades-volume
kind: issue
title: Open CASCADE measures a flat spheroid's volume up to 2.3e-4 short, and its misreading of the ellipse form is not reported to it
status: open
opened: 2026-12-26
priority: P3
cost: E
---

What is left of a misreading that the writer now goes round
(`Writer::spheroid_surface` in `crates/step-export/src/writer.rs`,
PR 11607). A spheroid longer than wide is written as its meridian
`ELLIPSE` turned about its axis, and any other as its half meridian, an
exact rational quadratic B-spline. All figures are from FreeCAD 1.1.2.

## The volume read off the spline is out

70 files were read: seven bodies, polar over equatorial radii of 10, 1.4,
1, 0.7 and 0.1, each upright at the origin and tilted away from it. All
are `isValid()`. Those written as an ellipse have their closed-form volume
to 1e-14. Those written as the spline are out by an amount that depends on
the face, and not on the ratio or the pose:

| face | relative error of the volume |
|---|---|
| whole, or a wedge of 1 or 4 rad | -2.3e-4 |
| a zone between two parallels | 1.0e-5, and 7.5e-6 for a 2 rad band |
| a cap | 3.6e-11 |
| a whole ball's pit in a slab, of the slab's volume | -4.6e-10 |

The imported surface is right: on the flattest whole one, 1560 points
stand within 4e-16 of the spheroid, with every normal outward. So the error
is in Open CASCADE's volume integral, and whoever measures there loses
digits. `spheroid_wedge.expect` carries a tolerance of 2.5e-4 for it.

## The misreading is not reported

Swept whole, the ellipse covers the surface twice, facing outward on one
half and inward on the other. `StepToGeom::MakeSurfaceOfRevolution` cuts it
to one half only where its **major** axis is the axis of revolution (the
`IsParallel(xAxis)` test). With equal radii, or a flat one, a face between
two parallels reads right, a whole one or a cap is invalid with volume 0,
and a wedge is `isValid()` with the wrong volume: 0.15 % short at 1 rad, 43 %
short at 4 rad. A report to Open CASCADE would carry those two wedges.

## One sliver still meets it

The writer compares the radii as they are stored, in metres, and Open
CASCADE compares them after it scales them to millimetres. Two radii one
rounding step apart can round to the same number there. Equatorial
1.1000000000000085 and polar 1.1000000000000087 do: the whole one comes in
invalid, and the 4 rad wedge `isValid()` and 43 % short. (That file was
made by editing the radii into one the writer wrote.) At 1 and
1.0000000000000002, which stay apart, both are right. Choosing the ellipse
only where the polar radius is longer by a few rounding steps would close
it. Both forms are exact, so the choice moves no geometry.
