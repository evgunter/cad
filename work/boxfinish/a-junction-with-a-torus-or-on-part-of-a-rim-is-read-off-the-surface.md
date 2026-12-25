---
id: a-junction-with-a-torus-or-on-part-of-a-rim-is-read-off-the-surface
kind: issue
title: An edge at a junction with a torus, or on part of a rim, is still read against the other surface
status: dispatched
opened: 2026-12-25
priority: P1
cost: M
branch: boxfinish/a-second-cuts-ties-are-ties
---


**Read**, `rim_wedge::Touch::parts` (`crates/topo/src/rim_wedge.rs`): *where an edge
meets the other face* is read against a junction's rim, and not against the other wall's
surface, only where

- the two walls are a sphere and a cylinder, and
- both end on the rim all the way round.

At any other junction that is read against the surface, as before
(`curved_face_arm`, `crates/topo/src/boolean/reduce.rs`). The edge stands within the band
of that surface beside the rim, and the reading leaves attempts open that no answer rests
on.

**How an edge leaves the rim is read off the rim at these junctions too**
(`sectors::leaves_the_rim`), wherever the glue holds which side the edge's surface is on.
It rests on the two carriers and on the end at the vertex, and not on where the faces run.
A quarter ball on a rod leaves 156 `SubSide` readings open for it, where it left 208.

So a bell on a rod, and a quarter turn of a ball on a rod, are not claimed to certify.

## Why the rule stops there

The first reading rests on this: the two faces share the rim and nothing else, so an edge
of one meets the other face at the rim or nowhere.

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

## Closed

The question of this row is answered: two walls that touch along a circle about one axis meet
at that circle and nowhere else, whichever way a torus runs round and however much of the rim
either face holds. An edge of either is read against the circle, and nothing of the junction is
left open for the bell, a quarter of it, or a quarter ball, at `f64` or in a box of no width.
A cone's two halves and a spindle torus are left out, and read as before.

**The documents do not certify yet**, for other reasons, each with its row:

- the bell: `which-conic-is-read-across-the-other-parts-a-box-from-its-members` at a half-width
  of 1e-6, and `a-separating-gap-left-open-splits-a-rod-and-half-balls-box` at 1e-4 and 1e-3;
- a quarter of the bell, and the quarter ball: a reading of the naming
  (`NameRead::OnMemberEdge`, `a-closed-member-edges-stretch-is-read-before-it-is-seen-to-be-closed`);
- the quarter ball also:
  `a-quarter-ball-on-a-rod-leaves-one-belly-open-where-its-faces-are-settled`.
