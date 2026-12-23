---
id: a-straight-edge-whose-vertices-stand-off-its-line-is-read-on-its-chord
kind: issue
title: A straight edge whose vertices stand off its held line by more than rounding is read on its chord, so over a box its direction is the box's width over its length
status: open
opened: 2026-12-23
priority: P2
cost: M
---

An edge's line is held once and nobody redraws it, with this one
exception.

**What is there.** The census and the point-in-loop walk read a straight
edge through its two vertices (`geom_brep::line_through`). They read it
along the direction its line holds only where that passes the second
vertex to the rounding of its coordinates. A vertex may legally stand off
its edge's line by the band's zero, and where two do so unlike, no one line
is the edge's and passes both. The reading is then the chord's, as every
reading was before.

**What it costs.** Over a box the chord carries the box's width over the
edge's length, so such an edge can leave a leaf undecided where its held
line would not. The same happens to an edge whose miss a box leaves open: a
turned edge's `|(b − a) × dir|` is enclosed about as wide as its vertices.

**A body turned about a far pivot too.** Its vertices carry the rounding of
the terms that cancelled, not of where they stand. Of the 468 edges of a
brick of one to three centimetres, turned once about a pivot at 39 angles,
371 are read on their chord with the pivot ten metres off, and 462 at a
hundred (PR 10137's second review, `r7`; nothing re-takes it).

**Why it is not charged instead.** A charge of the vertices' real offsets
would leave open, at `f64`, contacts near the band that the chord decides
rightly (PR 10113's follow-up weighed it).
