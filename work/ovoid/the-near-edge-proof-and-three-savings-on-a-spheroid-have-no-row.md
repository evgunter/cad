---
id: the-near-edge-proof-and-three-savings-on-a-spheroid-have-no-row
kind: issue
title: Six readings of a spheroid can be taken out or weakened and no test goes red: three steps of the near-edge proof, and clearance's chart window, the pole slivers and the step onto the surface
status: open
opened: 2026-12-27
priority: P2
cost: E
---


Found by the second reading of PR 11690, at `b45a151da6`, by switching one
reading at a time. The switches are `review/mut2.py` on the branch
`ovoid/review-spheroid-readers-w5-2` (`839abdfa45`), and the numbers below
are its own. Each left every row named `spheroid` green in `geom`,
`geom-brep`, `topo` and `sweep`, less `sweep`'s slow ones.

**Steps of a proof.** `SpheroidFaceRegion::beside_an_edge`
(`crates/topo/src/spheroid_region.rs`) reads a point's side of the one edge
it is near. By its proof each of these is a fault, and no point tried shows
one:

| Switch | What is taken out |
|---|---|
| 30 | the stand-off `2d²/bend` of the edge from its tangent |
| 33 | `4d` under the least radius of curvature |
| 31 | a slit is inside on both sides, and is read by its side instead |

**Savings.** Without each of these more is searched or refused, and
nothing wrong passes:

| Switch | What is taken out |
|---|---|
| 3 | clearance's chart window on a spheroid (`globe`, `crates/topo/src/clearance.rs`) |
| 4 | the slivers left out at its poles (`crates/topo/src/injective.rs`) |
| 15 | a query beside a spheroid moved onto it (`crates/topo/src/census/off_surface.rs`) |

**Done when** each of the six has a row that goes red without it, or is
taken out as doing nothing. For the first two a row needs a point whose
edge bends by about its distance from it, so at a coarse ε or a small
`m²/M`; for the third, a point beside a slit; for the last three, a count
of what is searched.
