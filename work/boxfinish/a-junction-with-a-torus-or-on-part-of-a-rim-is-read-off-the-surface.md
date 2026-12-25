---
id: a-junction-with-a-torus-or-on-part-of-a-rim-is-read-off-the-surface
kind: issue
title: An edge at a junction with a torus, or on part of a rim, is still read against the other surface
status: open
opened: 2026-12-25
priority: P1
cost: M
---


**Read**, `GluedPairs::parting_rim` (`crates/topo/src/boolean/mod.rs`): an edge that
leaves a junction's rim is read against the rim, and not against the other wall's
surface, only where

- the two walls are a sphere and a cylinder, and
- both end on the rim all the way round (`rim_wedge::Touch::is_the_whole_rim`).

Any other junction reads the edge against the surface, as before. The edge stands
within the band of that surface beside the rim, and the reading leaves attempts open
that no answer rests on. That is what stopped the half ball from certifying
(`a-union-on-a-shared-rim-never-certifies-over-a-box`). So a bell on a rod, and a
quarter turn of a ball on a rod, are not claimed to certify.

## Why the rule stops there

It rests on this: the two faces share the rim and nothing else, so an edge of one
meets the other face at the rim or nowhere.

- **A torus.** A circle does not cut a torus in two. A face of one may run round and
  come back to the rim, or to the other wall, from its far side. So the rim does not say
  where an edge of it meets the other face.
- **Part of a rim.** Where one face has no edge on the rim, the other may run on past
  it, beside the first one's edges.

## To do

1. Say what parts the two faces in each case. For a torus, a second circle or a bound on
   how far round the face runs. For part of a rim, what lies past the stretch's ends.
2. Count what the bell and the quarter ball leave open, at `f64` and in a box of no width.
3. Drive each as a document.

**Closes when** a rod with a bell on its cap, and one with a quarter ball, each certify a
leaf of positive width.
