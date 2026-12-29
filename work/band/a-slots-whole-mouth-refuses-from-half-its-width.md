---
id: a-slots-whole-mouth-refuses-from-half-its-width
kind: issue
title: "blend: the whole mouth of a slot with round ends refuses from half the slot's width up"
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P1
cost: E
refs: [11205]
---

A slot with round ends, cut through a block, its whole mouth blended. The two
straight sides' strips run away from each other over the block, so nothing
stands between them at any size. A fillet and a chamfer refuse
`FaceClearanceUncertified` from half the slot's width up all the same, in
place and turned: twice the size is read against the width between the two
edges (`Room::BetweenEdges`).

**The witness**: the slot `(0, 0; 0) (1, 0; 1) (1, 0.8; 0) (0, 0.8; 1)` (x, y;
bulge) through a block 13 square and 3 deep, its mouth at 0.42. The review of
PR 12165 drew eleven slots with bulge 1, and each refused so, with that
request's change and without.

**The cause.** `battery::chain_apart` takes two links off
`battery::consumption_sweep`, which holds two edges of a face to the distance
between them whichever sides their strips run to, where the links between them
turn less than a half turn. A round end turns a half turn exactly. Drawn with
the bulge `tan(180°/4)`, which is 0.9999999999999999 in `f64`, it turns a
rounding less, and nine of the eleven slots build in place. A turn in space can
take that back: such a slot built in place and refused at the normal (0.3,
-0.5, 0.8), and that is how it was first found.

**What would close it**: the pair read by which way its two strips run, and
not by how far the links between them turn.

## Closed

Two links of one chain on a flat face are read by the way their strips run as
well (`blend::strips`): where the whole of one strip lies on the far side of
the other's edge, the pair is no question. It is read on lines and circles, so
a slot that goes round a curve and one open at a side have it too. A bar as
wide as the slot still closes at half its width.

Held to volumes by `crates/sweep/tests/band_slots.rs`, in place and turned,
with round ends of a half turn and a rounding less.
