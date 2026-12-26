---
id: member-order-places-the-edge-where-a-glued-face-meets-another-shallowly
kind: issue
title: Which member is listed first can move an edge by many ε, where a glued face meets another at a shallow angle
status: open
opened: 2026-12-26
priority: P2
cost: M
design: true
refs: [near-coplanar-tops-under-a-shallow-wall-refuse-their-names-in-some-orders, 11426]
---


Found while weighing PR 11426 (2026-12-26).

## What is wrong

`[operations.operators]` and `[topo.one-record.kept]` let a union's written order decide which member's surface a glued face keeps: the first listed that holds. Any of them is within ε of every point of the face. But where a third face meets it at an angle θ, the edge between them moves by up to ε/sin θ when another record is kept. So the order in which the members are listed can place an edge, and its corners, many ε away.

**Measured**, by the review of PR 10872: at ε = 1e-6, one union of four blocks has a corner at x = 0.5 in 21 of its 24 orders, and at 0.5 + 28.6ε in the other 3. The numbers are in `work/borders/near-coplanar-tops-under-a-shallow-wall-refuse-their-names-in-some-orders.md` ("Some shapes give two tables instead"). There, names differ by order for the same reason.

A distance to such a corner, or a pose read off it, then turns on the order. `[intrinsic.contingent]` says that nothing is decided on the order things were listed in.

## The question

- Should the kept record be chosen by something that does not depend on the order? If so, by what, such that a reflected or moved input chooses the same one (`[intrinsic.invariance]`)?
- Or may order choose the record, so long as an edge that meets the glued face shallowly keeps the place that its own members gave it?

No reader can cure it: moving the written values by less than ε does not show that another order would have put the edge elsewhere. So it has to be cured where the record is chosen. Both clauses are ratified, so an answer that changes either goes to Ev.

P2, below the default for a gap that a design page discloses: it needs faces that differ by a fraction of ε under a wall at a few degrees or less, and no drawing is known to have met it.

**Closes when** the 24 orders give one body, or Ev has ruled that they need not.
