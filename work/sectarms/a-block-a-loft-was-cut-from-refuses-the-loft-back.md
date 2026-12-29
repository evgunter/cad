---
id: a-block-a-loft-was-cut-from-refuses-the-loft-back
kind: issue
title: A block that a loft was cut from refuses the union with that loft
status: open
opened: 2026-12-28
priority: P0
cost: M
---

(Block less loft) ∪ loft refuses, where the loft reaches the block's face from
inside along an edge. It should give the block. The block is `x` −3 to 1.4,
`y` ±3, `z` −1 to 4, and the lofts are squares of these half-widths, a metre
apart from `z` 0:

| loft | degree | refuses (block less loft) ∪ loft with |
|---|---|---|
| 1, 1.4, 1 | 1 | `SectionLoopUndecided` |
| 1, 1.4 | 1 | `SectionLoopUndecided` |
| 1, 1.1, 1.4 | 2 | `SectionLoopUndecided` |
| 1.4, 1, 1.4 | 2 | `SectionLoopUndecided` |

The same at ε 1e-9, 1.37e-12 and 1e-6, on the head of PR 11663, whose change
lets the first cut build. On main before it the first cut refuses.

The other way round, what lies past the ring of the degree-1 waist (1.4, 1,
1.4) and the block `x` 1 to 3, `y` ±3, `z` −1 to 3 united with the waist
refuses `CurvedBooleanUnsupported` on operand B's spline face.

Not traced, and only the cut body as operand A was driven.
