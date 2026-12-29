---
id: the-mouth-of-a-turned-slot-refuses-from-half-its-width
kind: issue
title: "blend: the mouth of a rounded slot refuses from half the slot's width up where the body is turned in space, and builds in place"
status: open
opened: 2026-12-29
priority: P1
cost: E
refs: [11205]
---

A slot with round ends, cut through a block, its whole mouth blended. The two
straight sides' strips run away from each other over the block, so nothing
stands between them at any size. In place it builds at every size tried up to
the block's room. Turned in space, a fillet and a chamfer refuse
`FaceClearanceUncertified` from 0.4 up, for a slot 0.8 wide: twice the size is
read against the 0.8 between the two edges (`Room::BetweenEdges`).

**The witness**: the slot `(0, 0; 0) (1, 0; 1) (1, 0.8; 0) (0, 0.8; 1)` (x, y;
bulge) through a block 13 square and 3 deep, turned to the normal (0.3, -0.5,
0.8), with x along n × (0.2, 1, 0.1), y along n × x and the origin at (0.3,
-0.2, 0.7); the mouth at 0.4 and at 0.45. Of a ladder over 34 outlines this is
the only mouth that refused so (2026-12-26). It is older than the cure of the
boss's foot, which changes nothing here.

**Where it is said**: `battery::consumption_sweep`, which holds two edges of a
face to the distance between them, whichever sides their strips run to, unless
`strip_decided` or the `apart` list takes the pair off. In place one of the
two takes this pair off, and in this pose neither does. Which one, and on what
reading, is not yet looked at.
