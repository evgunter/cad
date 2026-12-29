---
id: the-two-parts-of-a-loft-cut-at-its-rings-face-refuse-to-unite
kind: issue
title: The parts of a loft cut in two along the face its ring's edge lies in refuse to unite again, and a part with the whole
status: open
opened: 2026-12-29
priority: P1
cost: M
---

The degree-1 waist (squares of half-widths 1.4, 1, 1.4, a metre apart) and the
block `x` 1 to 3, `y` ±3, `z` −1 to 3, whose face `x` = 1 holds the waist's ring:

| Union | Refuses |
|---|---|
| (waist ∩ block) ∪ waist | `CurvedBooleanUnsupported`, on operand B's spline face |
| waist ∪ (waist ∩ block) | `FallbackExtentUnsupported` |
| (waist less block) ∪ (waist ∩ block), either order | `EdgeInFace { SplineFace }` |

Not traced.
