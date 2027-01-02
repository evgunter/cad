---
id: a-pinned-loft-parted-by-a-slab-refuses-every-next-cut
kind: issue
title: A pinned loft parted in two by a slab refuses every next cut: nothing reads that its two solids stand apart
status: open
opened: 2026-12-30
priority: P0
cost: M
---

Found by the review of PR 12336, and measured again on its branch at f64, ε
1e-9. That PR did not cause it: before it the first cut refused.

The square `[-1, 1]²` is lofted to its image turned half a radian about a line
through one corner. The slab `x ∈ (0.1, 0.6)` parts it in two solids, 0.5
apart, and that result is finished and holds its volume. Any next Boolean on it
refuses:

| Next tool, a rod upright through the body | Less it | In common with it |
|---|---|---|
| through one solid | refuses | refuses |
| through the other | refuses | refuses |
| across both | refuses | refuses |

Each says `SolidsOverlap { operand: A, unread: CurvedPierceUnsupported }`:
`boolean::solid_pairs` asks whether an operand's two solids overlap, and no
reading says that they do not. Yet the plane `x = 0.3` lies between them, clear
of both by 0.2 and more, and they have two plane faces that look at each other
across the slab. Not traced which of the readings gives up, nor why.

Two solids that nearly touch, or touch along a circle, have rows of their own
(`a-cut-by-two-round-pieces-that-nearly-touch-refuses-unread`,
`boxfinish/a-body-whose-two-solids-touch-along-a-circle-refuses-its-next-cut-unread`).

A second fault stands beside it: each refusal took 85 to 107 s in an
unoptimised build.

**Done when** all six build and hold their volumes.
