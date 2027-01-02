---
id: a-union-of-two-balls-less-a-tube-on-their-crease-builds-a-body-tier-3-prime-refuses
kind: issue
title: Two balls united, less a tube whose rim is their crease, builds a body that tier 3' refuses
status: closed
opened: 2026-12-26
closed: 2026-12-29
priority: P0
---


Found while PR 10944 was compared with main. Main and that PR's branch
answer it alike.

## What

Two balls of radius 0.806225774829855 (`√0.65`) about `(0, 0.6, 0)` and
`(0, 0.8, 0)` meet in the circle of radius 0.8 at `y` = 0.7. The tube is
the drum about `y` of radius 0.8 from `y` = 0.2 to 0.7, bored along its
axis with radius 0.3, so its upper outer rim is that circle. The union of
the balls less the tube, with every body poled on `x`, on `y` or aslant,
returns `Ok` at ε 1e-6, 1e-9 and 1.37e-12, with volume 1.794045246. Tier 3
passes it. `validate_pseudomanifold`, given the result's own
`contacts()`, refuses it: `UnrecordedContact { EdgeEdgeOverlap }`, with a
witness at `x` = −0.80 on the pole `y`.

Poled on `z` it refuses `SectionInvariant` ("no outer-loop point …").

A simpler pose answers the same poled on `y` or aslant: the meet of the two
such balls about `y` = 0.1 and 0.3, less the cone about `y` of base radius
0.8 at 0.2 with its apex at 1.2. The balls' crease is the cone's rim, and
the volume is 1.139639482.

By the geometry, not traced, of the first pose: just below the circle the first ball reaches
past the drum and the second does not, so what is left outside the drum
touches what is left above it along the circle and nowhere else.

## Done when

The boolean records the touch, or refuses typed, at every pole and at the
three ε.

## Closed

It refuses typed. Four sheets meet along the crease, the join pairs each operand's two with the other's, and
the material pairs them otherwise, so a record of the touch would not have made the body right: its edges'
wedges overlap. The result gate now reads the wedges of two edges along one curve as it reads those on one
line, and refuses `LineWedges` with the curve named, at every pole that gets that far (on `z` the first pose still refuses
`SectionInvariant`), in both orders of the meet and at the three ε. `sweep`'s
`the_result_gate_reads_a_curves_wedges` holds both poses.

Building the answer, two solids that touch along the crease, is
`work/cleavetail/a-difference-whose-partner-ends-inside-a-slit-overlaps-its-wedges.md`.
