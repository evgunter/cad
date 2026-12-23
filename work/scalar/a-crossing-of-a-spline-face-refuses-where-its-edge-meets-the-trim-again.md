---
id: a-crossing-of-a-spline-face-refuses-where-its-edge-meets-the-trim-again
kind: issue
title: A strict crossing of a spline face refuses where the same edge meets the face's trim elsewhere: a spline has no distance here to say the two apart
status: open
opened: 2026-12-23
priority: P3
cost: M
---


Found in the re-read of the trim-side unit (PR 9799). Read off the code, not
measured: the one spline-face fixture with a trim edge inside its chart
(`face_reading_rows::spline_wall_face`) reads every crossing off its boundary
`Placed::Unplaced`, which `trim_side` answers before it asks the trim.

**What is wrong.** `face_reading::on_the_trim`
(`crates/topo/src/boolean/face_reading.rs`) asks of each place the edge meets
the trim whether the edge stays on the surface from the crossing to there
(`curve_face::Stored::until`). The answer needs a point's distance from the
surface. `carrier_distance::height`
(`crates/geom-brep/src/curve_face/carrier_distance.rs`) has none on a spline
or a spindle's sheet, so there `Stored::near` is the whole span and `until`
answers `Undecided(None)`. A crossing well inside the face, whose edge also
meets the trim somewhere else strictly inside the span, refuses as
`TrimUnread::Stretch`. Read at its own point it was `In`.

**Which kinds reach it.**

- A spline face (`Surface::Nurbs`), crossed by a line, a circle, an ellipse
  or a spline: `curve_face::route` has a lane for each.
- Not a spindle's sheet: no curve has a lane against it, so no crossing of
  one is read.
- Not `Surface::Approx`, which has the lanes but is off the Boolean's
  roster (`reduce::boolean_arm_exists`).
- Not a plane, cylinder, cone, sphere or ring torus, which have a distance.

It takes a second coincidence (the edge on the trim within the band, away
from the crossing), and the refusal is typed.

**What would close it.** A certified bound on a point's distance from a
spline chart over a piece of the edge, or a cheaper certificate that the edge
has left it: `Leaves` needs only one point decided off, which the spline
face's own clearing boxes already decide.
