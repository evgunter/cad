---
id: a-block-a-loft-was-cut-from-refuses-the-loft-back
kind: issue
title: A block cut by a tool that reaches its face along an edge inside it refuses the union with that tool
status: open
opened: 2026-12-28
priority: P0
cost: M
---

(Block less loft) ∪ loft refuses, where the loft reaches the block's face from
inside along an edge. It should give the block. The block is `x` −3 to 1.4,
`y` ±3, `z` −1 to 4, and the lofts are squares of these half-widths, a metre
apart from `z` 0:

| loft | degree | (block less loft) ∪ loft, and loft ∪ (block less loft) |
|---|---|---|
| 1, 1.4, 1 | 1 | `SectionLoopUndecided` |
| 1, 1.4 | 1 | `SectionLoopUndecided` |
| 1, 1.1, 1.4 | 2 | `SectionLoopUndecided` |
| 1.4, 1, 1.4 | 2 | `SectionLoopUndecided` |
| 1, 1.2, 1 | 1 | `ShellWitnessExhausted` |

The last loft stands clear inside the block, so what it leaves is a cavity;
that one owes nothing to an edge in a face. The other four refuse at
`loop_roles` (`crates/topo/src/boolean/join.rs`).

The same at ε 1e-9, 1.37e-12 and 1e-6, on the head of PR 11663, whose change
lets the first four be cut out at all. On main before it that cut refuses.

**A planar prism refuses the same way, on main as well, so it takes no spline
wall: trace that one first.** The block `x` −3 to 1.4, `y` ±3, `z` −1 to
4, less the triangular prism (0, 0), (1.4, 1), (0, 2) in `x`–`z` over `y` ±1,
united with that prism again: `SectionLoopUndecided` in either order, at the
three ε. A round-sided prism does too. The same prism across the whole width
of a narrower block refills. What the refusals share is a slit that ends
inside the face.

**The parts of a loft cut in two along its ring's face refuse as well.** The
degree-1 waist (1.4, 1, 1.4) and the block `x` 1 to 3, `y` ±3, `z` −1 to 3:

| Union | Refuses |
|---|---|
| (waist ∩ block) ∪ waist | `CurvedBooleanUnsupported`, on operand B's spline face |
| waist ∪ (waist ∩ block) | `FallbackExtentUnsupported` |
| (waist less block) ∪ (waist ∩ block), either order | `EdgeInFace { SplineFace }` |

Not traced: that these share a cause with the table above is not shown.
