---
id: a-corner-in-band-of-another-solids-edge-refuses-in-both-orders-of-the-solids-where-main-built-one
kind: issue
title: A corner in band of another solid's edge on one slab refuses in both orders of the solids, where main built one
status: open
opened: 2026-12-27
priority: P2
cost: M
---

**Found** by the review of the unit
`a-fate-cut-touch-end-on-an-edge-of-its-faces-division-is-unplaced`, in 6 of 307,560 drawn
operations.

One body of two solids stands on the slab `[-2, 2]² × [-0.5, 0]`, both `z` in [0, 0.5], at
ε = 1e-9, `f64`, at rest:

1. a triangle in `(x, y)`: (0.5, 2.4 ε), (0.75, 0.5), (0.25, 0.5);
2. a block, `x` in [0, 1] and `y` in [-0.6, 0].

Body ∖ slab refuses `Escalated`, `FateRead::RunOn`: whether the triangle's corner stands on the
block's edge reads in band. Main before the unit built it in this order, at 0.3625, and refused with
the solids written the other way round. Now both orders refuse alike.

A sweep of 252 documents (1,512 operations) finds it with the corner 1.1, 1.5, 2, 2.4, 3, 4, 5, 6, 8
and 9 ε from the edge, which is the whole of the band between its zero and its escalation.

**The refusal is likely right.** The corner is neither on the edge nor clear of it, so the face
may be divided there or not. What main built in one order was the face left uncut, or a cut that never
asked, and which of the two solids was written first decided it.

What may be asked is whether the operation needs the answer. The body that is left does not turn on
it: the slab's top goes whole, and both solids stay as they are. The cut is there for the names and
the discard rows alone, and a face left uncut has a record of its own (`BooleanNaming::uncut`).

**Done when** either the operation builds in both orders, with a record that says which division was
not read, or the refusal is found right and this is closed with the reason.
