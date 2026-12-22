---
id: the-pole-sliver-reading-stops-at-a-sphere-cell-reaching-its-pole
kind: issue
title: The pole-sliver reading covers only a sphere cell reaching its pole: cells beside a pole, cone and spindle apexes and spline collapsed sides are read whole
status: open
opened: 2026-12-11
---


## Finding

`injective::sphere_pole_slivers` (PR 9028) reads a sphere cell whose
band off the poles holds none of its face as its slivers at the poles.
`clearance::cell_hulls` reads it through `LocalMemo::poles`. It stops
at three places, and in each the cell is read whole as before:

- **A sphere cell beside a pole that does not reach it.** The reader
  returns `None` at its cost gate (`POLE_REACH_SLACKS`). Yet the same
  proof reads such a cell as vacant: its band is the whole cell, so if
  the boundary's boxes are clear and its station is `Out`, it holds
  none of the face. Probe run 48905375089 measured an ungated version
  on the two-lunes witnesses. The remaining `--` distance splits fell
  from 1,087 / 1,168 / 3,687 to under 54 / 236 / 236. It was not kept,
  because its cost on bodies that embed was not measured.
- **Other singular points of a chart.** A cone's apex, a spindle
  sheet's apexes and a spline chart's collapsed side are singular as
  a sphere's poles are. Their charts are not read (the reader returns
  `None` off a sphere). The proof's step 2, that `S` is one to one up
  to whole turns off the singular latitude, holds on a cone's nappe
  and on a spindle sheet's canonical range. On a spline's collapsed
  side it needs its own argument.
- **A cell reaching both poles.** It names two slivers, and
  `cell_hulls` reads it whole, because one hull over the two slivers
  is the cell's own hull again. A hull per sliver would need
  `apart_by_support` over a union.

None of these is unsound: each reads a cell whole. They spend the
pair budget on cells the reading could part. That is the
`curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented`
class, on singular points.

## Owed

Measure the ungated reading's cost on the `topo` and `sweep` slow sets,
and keep it if it pays. Read the cone apex and the spindle apexes under
the same proof with their own twin-sheet rule (`on_nappe`, the
spindle's `sheet_apex`), each with rows like PR 9028's
`clearance::pole_part_rows`.
