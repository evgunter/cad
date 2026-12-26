---
id: a-bodys-edge-ending-at-its-own-walls-corner-refuses-the-ops-behind-its-touch
kind: issue
title: A body's edge that ends at a corner of its own wall refuses some ops at the carry, in one operand order
status: dispatched
opened: 2026-12-26
priority: P1
cost: M
branch: cleavetail/edge-at-own-wall-corner
---

Found while closing
`an-op-where-a-body-touches-its-own-wall-along-an-edge-ends-in-a-classification-invariant`,
whose refusal hid it. At ε 1e-9, `f64`.

`CarryRefused { row: Carried(A), refusal: Unread { record: 0, cells: [Edge, Face] } }`:
the carry cannot read the images of a record that the body *brought* to the op
(its edge lying in its own wall), so the op refuses.

**The body.** By unions: the box `[-2, 2]²`, `z` 0 to 1; on it the slab
`[-1, 1] × [0, 1]`, `z` 1 to 1.2; and on it, standing against the slab's wall by
an edge, the prism over (0, 0), (l, -1), (r, -1), `z` 1 to 1.4, with `l` in
(-1.2, -0.1) and `r` in (0.1, 1.2). The post's edge meets the wall's corner at
one end, `z = 1`, and leaves the wall at its rim, `z = 1.2`.

**The tools.** A prism over a triangle with a corner at the origin and two sides
of 0.7 m, its top at `z = 1.2`, that straddles the wall's plane or lies flush
with it. For one, the sides at 129.2 and 219.2 degrees from `+x`, `z` 1 to 1.2.

**What is seen.** 16 of 1,100 random ops of this family, every one a union with
the body first or, flush, in both orders. Where the tool straddles, `tool ∪ body`
builds at its closed-form volume from the same two solids. Not traced: which image
goes unread, and why the order decides it.

Two more refusals show in the family, both typed and both known.
`EdgeInFace { gap: DividedEndTouched }` and `Unplaced`, for a tool cut from inside
the slab, are `work/parting/the-boolean-parting-refuses-its-rarer-configurations.md`.
`Join(Euler(NotSameFace))`, for a tool flush with the wall, refuses on main too, in
the other order and in the cut and the meet
(`work/tang/a-slab-on-a-bores-rulings-from-inside-refuses-at-the-join-in-every-op.md`
has the same error on a bore; whether it is one fault is not known).
