---
id: a-flat-spheroids-pole-face-is-misread-by-open-cascade
kind: issue
title: Open CASCADE misreads a spheroid at least as wide as it is long, where the face holds a pole
status: open
opened: 2026-12-26
priority: P2
cost: E
design: true
---

Found while writing the spheroid's printer
(`work/ovoid/a-spheroid-writes-exact-step-as-a-surface-of-revolution.md`),
2026-12-26. The file's surface is exact, and `advanced_face`'s and the
swept surface's rules in STEPcode's AP214 schema admit it (the standard's
prose was not at hand, so whether it frowns on a swept curve that crosses
the axis is not known). Open CASCADE still reads some of these files
wrongly, and sometimes without a word.

## What

`Writer::spheroid_surface` (`crates/step-export/src/writer.rs`) sweeps the
whole meridian `ELLIPSE`, so the surface is covered twice: its normal
points outward on one half and inward on the other. Open CASCADE cuts the
swept ellipse to the half from pole to pole only where the ellipse's
**major** axis lies along the axis of revolution
(`StepToGeom::MakeSurfaceOfRevolution`, its `IsParallel(xAxis)` test). So
it does that for a spheroid longer than it is wide, and not for one wider
than it is long, or with equal radii.

Measured in FreeCAD 1.1.2, for polar over equatorial radii of 10, 1.4, 1,
0.7 and 0.1, each upright at the origin and tilted away from it:

| face | longer than wide | equal or wider |
|---|---|---|
| between two parallels, whole or a 2 rad band | right | right |
| whole, or a cap | right | invalid, volume 0 |
| a wedge of 1 rad | right | `isValid()`, and the volume 0.15 % short, or 5 times too large (tilted, at 0.1) |
| a wedge of 4 rad | right | `isValid()`, and the volume 43 % short |

"Right" is the closed-form volume to 1e-14. A pit cut by a spheroid
behaves the same way (10, 1.5 and 0.1 measured).

## The choices

- **Leave it.** The ellipse is what a reader can recognise as a spheroid.
- **Write the half meridian as an exact rational quadratic B-spline**, for
  every spheroid or for the flat ones alone. `advanced_face`'s `wr6` takes
  a `B_SPLINE_CURVE` and not a `TRIMMED_CURVE`, so this is the one way to
  cover the surface once. All 60 files above then import valid, and on
  the flattest whole one the imported surface is the spheroid to 4e-16 at
  1560 points, with every normal outward. The volumes that Open CASCADE
  reads off them are up to 2.3e-4 out, by the same amount at every ratio,
  so a tool that measures there loses digits. It hides the ellipse from a reader, which is why the
  crate's docs keep conics off that road ("Conics do not take the
  rational-quadratic road").
- **Report it to Open CASCADE**, whichever is chosen.

Seaming the ellipse elsewhere does not help: with `semi_axis_1` along the
axis, equal radii import right, and a flat spheroid's bands come in inside
out.
