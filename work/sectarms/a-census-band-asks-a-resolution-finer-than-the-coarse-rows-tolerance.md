---
id: a-census-band-asks-a-resolution-finer-than-the-coarse-rows-tolerance
kind: issue
title: A census volume band asks a resolution finer than the 1e-6 row's tolerance on a body with much trimmed wall
status: open
opened: 2026-12-10
---


The every-op census harness measures each built result at a resolution
of 1e-6 m and asserts the bracket is within `1e-6·max(|V|, 1)` of the
volume (`crates/sweep/tests/common/op_census.rs`, `measure`, `band`,
`RESOLUTION`). A resolution is a mean displacement of the boundary, so
the bracket it leaves grows with the area the quadrature lanes measure,
whatever the volume. A body with enough trimmed spline wall is not
bracketed to its band at 1e-6 m, and 1e-6 m is the finest resolution
the 1e-6 row measures at (`ResolutionFinerThanEps`).

No census body was such a body until the plane's carried arc was imaged
on a lofted wall (PR 7537). Main refuses each cell below by the image's
miss (`PlaneNurbs(Limb { limb: ImageMiss, .. })`); with the one image
function they build. The lofted cylinder joined to a slab through its
wall measures 6.7884435760 m³ against the closed form
`2π + 1 − 0.5·0.9894834285 = 6.7884435930` (1.7e-8 apart), its bracket
± 1.09e-5 against a band of 6.79e-6.

The assertion and the band are unchanged. Each body is measured at
the finer of 3e-7 m and the row's ε (`op_census::resolution`), the
finest that brackets the brick and rod cells within the band wherever
ε allows it (the brick union at the default ε: ± 1.74e-6 at 3e-7 m,
± 7.55e-6 at 1e-6 m, against a band of 6.35e-6). So the results pinned
are those of the 1e-6 row, where ε is the finest resolution the row
measures to. Each census lists its own (`UNMEASURED` in
`spline_spiric_operands.rs` and `spline_subtract_intersect_census.rs`,
read through `op_census::Unmeasured`), with how each stops:

- a bracket wider than its band (`Stops::Wide`): the reading is
  returned with its own pad, so it is still held to its volume oracle
  and to the shared `V(O ∩ B)` within that bracket, and the pin is red
  the day it is measured within its band;
- the wavy loft's meet stops at its floor short of the resolution
  (`Stops::Panics`), and is not read.

A census asks at its end that every pin at its row named a result it
read, so a renamed placement is red rather than silently unpinned.

What is open: at the 1e-6 row these results' brackets are wider than
the band. Either the measure brackets a trimmed spline wall more
tightly at a given resolution, or the census holds such a body by
another oracle, or its band follows the resolution and the measured
area. Widening the band is a change to what the census holds every
other cell to, and was not made in the PR that met this.

Measured on PR 7537's head, opt-level 2, pad against band at the 1e-6
row:

| result | pad | band |
|---|---|---|
| lofted cylinder / slab through the wall / O∪B, B∪O, O∖B | 1.09e-5 – 1.10e-5 | 5.79e-6 – 6.79e-6 |
| … / O∩B, B∩O, B∖O | 1.46e-6 – 1.64e-6 | 1e-6 |
| lofted cylinder × a brick across the wall / B∪O | 7.65e-6 | 6.35e-6 |
| lofted cylinder × a cylinder rod across the wall / O∪B, B∪O, O∖B | 7.36e-6 | 6.25e-6 – 6.32e-6 |
| lofted cylinder × a slab through every wall / O∪B, B∪O, O∖B | 1.09e-5 – 1.10e-5 | 5.79e-6 – 7.29e-6 |
| … / O∩B, B∩O, B∖O | 1.46e-6 – 1.64e-6 | 1e-6 – 1.005e-6 |
| wavy loft × a slab through every wall / B∖O | 2.24e-6 | 1e-6 |
| wavy loft × a slab through every wall / O∩B, B∩O | stops at its floor short of the resolution | |

The slab's cells read again on main at 4ac905217d9 (2026-12-26, the every-wall
census): O∪B and B∪O ± 1.113e-5 in a band of 7.29e-6, O∩B ± 1.390e-6 and
B∩O ± 1.357e-6 in 1e-6, B∖O ± 4.087e-6, all pinned wide; O∖B ± 1.633e-6 in
5.79e-6, pinned in its band. Each meets the resolution asked for. Where in
the range below it a reading lands moves with any change to how a trim is
cut, so these pins move with such changes and say nothing of the bracket's
truth.

At 1e-12 the rod's three results were refused by the mass-property
door on a non-finite area enclosure, each after some twenty minutes:
the lofted cylinder's trim held a near-vertical chord (`1.1e-28` wide,
`0.35` high) whose affine reading rounded below the chart at its low
end, and the rational chart's hull refused there
(`props::quad::trimmed::chord_polygon_area`). PR 7537 reads such a
chord inside its own ends; the rod union at 1e-12 now measures
6.3224860940 ± 1.74e-6 at 3e-7 m against the closed form 6.3224860242.

## Another cell stops so since 2026-12-24 (SECT, 2026-12-25)

`spline_subtract_intersect_census` at ε 1e-6: wavy loft × a cone frustum,
B∖O, panics stopped at `floor`, and no pin of `UNMEASURED` names it. It is
one of the reds of the nightly of 2026-12-25 (run 51731502766, head
`977a256b551`).

- It passes at `160b738d1bd` (PR 10303's merge, a hosted run) and fails at
  `73e81dadd26` (the parent of PR 10297's merge, a local run). So the merge
  that turned it is between those two on main. Not bisected further.
- Not looked at: whether the body changed, or only how it is measured.
- **A lead, by reading only:** PR 10281 (`3e5f2978695`) is in that interval,
  and gives a closed loop on a spline wall's chart a carrier where the
  section refused `NoCarrier::ChartLoop`. So the pose may have refused before
  and build since, with a result that the 1e-6 row cannot measure. The test
  is this row at `3e5f2978695` and at its first parent.
