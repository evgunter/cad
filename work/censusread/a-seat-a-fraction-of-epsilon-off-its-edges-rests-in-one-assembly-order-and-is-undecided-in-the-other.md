---
id: a-seat-a-fraction-of-epsilon-off-its-edges-rests-in-one-assembly-order-and-is-undecided-in-the-other
kind: issue
title: A seat whose edges stand a fraction of ε apart rests in one order of the assembly and is undecided in the other
status: open
opened: 2026-12-26
priority: P2
cost: M
---

## Finding

At ε 1e-9, on main at `f2434bd616c` and on PR 11369 alike. A block over
2 ≤ x ≤ 3, -1 ≤ y ≤ 3 stands from z = 0 to 1. On it, from z = 1 to 2, stands the
union of a square [0, 2]² and the quadrilateral (3, 1), (4, 3), (0, 4), (1, 1),
the whole of it moved by (-0.4e-9, 0.3e-9). So the square's wall runs along the
block's within the zero band, and the quadrilateral rests on the block over an
area.

`graft_disjoint_all_keyed` of the two and `finish_assembled`:

| grafted first | records | findings |
|---|---|---|
| the upper piece | 3 | none |
| the block | 0 | a `VertexOnEdge`, an `EdgeEdgeOverlap` and a `ConformalPatch` off the record, and one `CensusUndecidable { reason: MayOverlap }` between the solids: "they touch, and whether they overlap there is undecided" |

Both boolean orders build the union at 14.333333. So the rest is the right
answer, and which solid is listed first decides whether it is given.

## What is not known

Which reading differs. The upper square's corner near (2, 0, 1) stands 0.4e-9
off the block's edge, in the zero, and that corner is the witness of the
`VertexOnEdge` that the refused order reports. Not traced.

Met once in 150 random assemblies of pieces moved by up to 30 ε, and not in
1,050 whose pieces stand exactly. In a second of the 150 the two orders differ by
one escalation among some hundred.
