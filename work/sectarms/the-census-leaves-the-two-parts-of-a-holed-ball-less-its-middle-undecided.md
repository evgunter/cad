---
id: the-census-leaves-the-two-parts-of-a-holed-ball-less-its-middle-undecided
kind: issue
title: A holed ball less its own middle slice is two sound parts, and the census cannot say that they stand apart
status: open
opened: 2026-12-26
priority: P1
refs: [census-cross-solid-curved-pairs-undecidable-on-shell-results]
---


Found by the re-review of PR 10944.

## What

A ball with holes, less its own slice between two planes across `y`, is two
parts of one body that lie on either side of a gap 0.2 or 0.4 wide. The
boolean returns them with the right volume, and tier 3 passes them. Tier 3′
answers `CensusUndecidable`: "a curved face of one is within reach of the
other". The pair that it names is one face of each part, both curved, so the
census's cross-solid arm clears the two by neither a gap nor a reading.

Six poses of the review's set, unit ball about the origin, at ε 1e-9:

| pole | holes | slice | volume | faces, edges, vertices |
|---|---|---|---|---|
| aslant | one peg | −0.2 to 0.2 | 2.921744696 | 6, 10, 8 |
| aslant | three pegs | −0.2 to 0.2 | 2.851857084 | 10, 16, 12 |
| aslant | a peg and a dimple | −0.2 to 0.2 | 2.898465975 | 7, 9, 8 |
| aslant | a peg and a dimple | 0.3 to 0.5 | 3.612654705 | 7, 9, 8 |
| aslant | three dimples | 0.3 to 0.5 | 3.627463457 | 8, 16, 14 |
| `x` | three dimples | 0.3 to 0.5 | 3.627463457 | 8, 15, 13 |

Main at 986323f1e8ae builds the last four and refuses the first two
(`TornComponent`), which PR 10944 builds. Aslant is the pole
`(0.48, 0.6, 0.64)`. The pegs are the drum about `y` of radius 0.15 from 0.5
to 1.5, turned about `z` and then about `y` by (2.4, 0.3), (1.2, 1.1) and
(0.5, 2.0); the one peg is the second.

## The first two, checked by hand

- **One peg.** Its hole enters the cap above 0.2 through the sphere and
  leaves through the flat, so that part is a cap with a tunnel: the sphere,
  the flat, the tunnel's wall and what is left of its floor. Edges: the rim,
  the mouth, the ball's seam, the wall's seam, the floor's rim in two arcs,
  and the flat's sections with the wall and the floor. That is 4 faces, 8
  edges and 6 vertices with two rings, so genus 1, as a tunnel has. The
  other part is a plain cap: 2, 2 and 2. In all 6, 10 and 8, as built.
- **Three pegs.** The other two holes are blind and clear of both flats, one
  in each part. Each adds a wall and a floor, 3 edges and 2 vertices. In all
  10, 16 and 12, as built.

In the first, the pair is the tunnel's wall and the other part's sphere.

## Where

`census.rs`, `Undecided::CurvedWithinReach`. The cause is that of the row in
`refs`, which waits on the at-rest gate; there the bodies are nested shells.
Here a plane between the parts clears them, and both flats are such planes.

## Done when

All six pass tier 3′ at the three ε, and two parts whose curved faces do
touch are still refused.
