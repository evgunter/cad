---
id: the-angle-between-two-faces-at-a-vertex-shared-alone-is-not-stated
kind: issue
title: The angle between two faces at a vertex shared alone is not stated in [topology.tiers]; the question composes the two faces' elevations off one plane there, as across an edge
status: closed
closed: 2026-12-14
opened: 2026-11-30
priority: P2
---

**Closed: superseded** (2026-12-14): `[topology.tiers]` no longer reads an angle between the faces beside what they share, at an edge or at a vertex shared alone; it asks distances of the parts that do not meet what they share, the same at a vertex as across an edge. The design question it held has no clause left to read.

Found by `embed/near-run` (the unit
`the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs`),
and named as unsettled in PR 7673's body.

`docs/DESIGN.md` `[topology.tiers]` says the question "reads both
through the angle between the two faces (across an edge, the wedge or
what is left of the turn, whichever is less …)". Its gloss of the angle
is scoped to an edge. At a vertex two faces share alone the lever is
defined by the same text (how far the narrower face runs out from the
vertex to the nearest part of its boundary that does not hold it, or
its own far side), but "the angle between the two faces" is not.

**What is built.** `injective::Opening::sine` composes there as across
an edge: each face's reading is the least sine at which it leaves a
plane through the vertex (`sign_on`'s `Zero::Point` takes the lesser of
its two sides', a collapsed side its own), and the two are composed as
`sin(α + β)`, one from a right angle on. Elevations off one plane, to
opposite sides, add, so this is a lower bound of the least angle
between a direction of one face and a direction of the other at the
vertex. It is the only reading known under which `[tolerance.epsilon]`'s
displacement holds there (a point of one face `r` from the vertex is at
least `r` times that sine from the other face), and it is never more
than the sum of the two sines that was built before, so it only refuses
more.

**Measured before it was built** (the unit's design note): composing at
every vertex-alone pair moved no holding row of the suite file or the
`injective::` units, and no line of the tour's walk.

**The question for a designer:** state the angle at a vertex shared
alone in `[topology.tiers]`, or say that the clause's "angle between the
two faces" already means the least angle between their directions
there.
