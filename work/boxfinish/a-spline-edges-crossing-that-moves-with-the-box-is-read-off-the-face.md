---
id: a-spline-edges-crossing-that-moves-with-the-box-is-read-off-the-face
kind: issue
title: A spline edge's crossing with a face is held at one parameter over a box, so a box that moves the crossing by more than the band refuses
status: open
opened: 2026-12-26
priority: P2
cost: H
---


**What happens.** Where a spline edge meets a face, `geom-brep`'s composite walk halves a bracket down to one parameter and reads
there how far the edge stands off the face (`CompositeRead::RootOn`, `curve_face/composite/walk.rs`). Over a box whose members cross
at different parameters that one parameter stands off by as much as the crossing moves, so a box that moves it by more than the band
refuses, and names the read.

**Measured (2026-12-26, main `3b4d395872c`).** A 2 m square lofted 1 m up to the same square turned by about 16°, split by the plane
`z = 0.4`, the loft's height being the variable. At ±1e-3 the read is [−4.0e-4, 4.0e-4] m and at ±1e-5 [−4.0e-6, 4.0e-6] m. The split
refuses `CrossingEscalated { door: SplineComposite, .. RootOn }` in half a second and 83 MB. At `f64` it answers. The same loft with
its height fixed and its top's size the variable passes, since its edges cross the plane at one parameter.

**What it costs.** A cut whose place along a loft's edges depends on the variable: the loft's height, or the plane's.

**What may be a cure.** PR 11671 gives two curves' crossing over a box as an enclosure of every member's own crossing, by one Newton
step from the place found. Not tried here.

**Not the row** `a-spline-spans-crossing-over-a-box-leaves-its-slope-and-bracket-open`, where the box answers with a crossing and
leaves other reads open.

**Done** when the split passes this read at ±1e-3, or the row says why no cure holds for every member.
