---
id: a-lump-met-with-a-slab-refuses-that-a-found-contact-of-two-faces-is-unread
kind: issue
title: A lump of wedges met with a slab refuses that a contact found between two faces is unread, where the other order of the operands builds
status: open
opened: 2026-12-26
priority: P1
cost: M
---

**Found** by the unit `a-fate-cut-touch-end-on-an-edge-of-its-faces-division-is-unplaced`. Main
refuses the document below too. Others came to this refusal once their fate cut was placed.

The slab is `y` in [-1, 5], `z` in [-0.5, 1], `x` in [-1, 5]. Each wedge is a triangle in
`(y, z)` over a range of `x`, and the lump is the wedges united in the order given. `f64`,
default ε, at rest.

| wedge | `(y, z)` | `x` |
|---|---|---|
| 1 | (2, 1), (2.75, 0.5), (2.75, 1.25) | 0 to 1 |
| 2 | (2, 1), (1.25, 1), (1.5, 0.5) | 0.5 to 1.5 |
| 3 | (2, 1), (1.5, 1.5), (1.5, 0.5) | 0 to 1 |

`lump ∩ slab` refuses `CarryRefused { row: Found, refusal: Unread }`, the record's two cells being
faces. `slab ∩ lump` builds 0.4375, `lump ∖ slab` 0.21875 and `slab ∖ lump` 53.5625, which agree.

**How often.** 25 and 26 of the operations of 2,000 drawn lumps each (six to a lump) came to it from
the fate cut's refusals, and 944 of 113,350 on a small grid of two and three wedges refuse with it.

**Not traced**: which contact it is, and why one order reads it.

**Done when** the document builds in both orders.

**A plainer document** (PR 11986 and its review). A frame, `|x|, |y| ≤ 2.5` less `|x|, |y| ≤ 1.2`, `z` in [1, 2].
A round plug of radius 1.2 in the hole, its circle in 3, 5 or 6 arcs from azimuth 0
(`sweep::test_support::cylinder_of_arcs_at`), `z` in [1, 2.5], united with the frame. A plate, `|x|, |y| ≤ 3`, `z` in
[0, 2]. lump ∪ plate refuses `CarryRefused { row: Carried(A), refusal: Unread }`, in every turn of the join's list, both
ways. plate ∪ lump builds, and so does the union with four arcs, of which every end is a touch. At `Interval` the four
arcs refuse so too, by the review's run. With the plug as high as the frame none does.
