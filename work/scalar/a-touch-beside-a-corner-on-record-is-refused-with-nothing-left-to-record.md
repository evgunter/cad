---
id: a-touch-beside-a-corner-on-record-is-refused-with-nothing-left-to-record
kind: issue
title: A disc on its rim, a ball or a leaning ring whose lowest point is a little past a corner on record is refused, and the census asks for no other record
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P1
cost: E
pr: 11319
---


Found by the count that followed PR 11219, over the four fast sets on
`1659bda4d4d`. The rows that hold the first body drop every
`CensusUndecidable`, so they stayed green.

## What is refused

A body that touches a slab at one point, where a corner stands within ε of the
slab and the touch is a little further along, by up to about `√(Rε)`:

- a half-unit disc on its leaning rim, its corner 1e-10 over the slab and its
  lowest point 11 µm further along the rim (`crates/sweep/tests/point_touch_records.rs`,
  `disc_on_its_rim`, ε 1e-9);
- a half-unit ball whose pole is 5 ε or more from its lowest point;
- a ring that leans 0.6 rad, in 23 of 55 poses at ε 1e-9.

With nothing on record the census asks for the corner on the slab. With that on
record it asks for nothing more, and leaves the faces at the touch and the two
solids undecided. A record of the disc's edge is stale. One of the ball's face
is stale or in band in most poses, and is never asked for. Before PR 11219 each
was sound with its corner on record.

## Why

Whose a touch near an end is, is the end rule's to say
(`crates/geom-brep/README.md` C5): the end's, where the way to it stays within
the band. `crates/topo/src/census/stands_on.rs` asked a question of its own,
whether the lowest point is *at* the corner, and asked nothing of a lowest
point inside a face.

## Closed by PR 11319 (2026-12-26)

A lowest point on the plane is an end's touch where an end of its edge is on
the plane too, and a lowest point inside a ball's or a leaning ring's face is
the touch of the face's boundary on record, as those carriers' low points are
in one piece. The disc, the ball and the ring are sound again with the corner
on record at every lean from 30 ε to 1 rad. One pose of a spline tube's keel
still refuses
([its row](a-spline-keel-beside-its-corner-is-refused-with-nothing-left-to-record.md), P2).
