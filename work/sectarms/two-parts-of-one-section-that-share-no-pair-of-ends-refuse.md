---
id: two-parts-of-one-section-that-share-no-pair-of-ends-refuse
kind: issue
title: A section that one solid keeps whole and the other in parts refuses their union
status: open
opened: 2026-12-29
priority: P1
cost: M
---

Found by the unit that places two edges of one pair of surfaces on its
section (`crates/topo/src/boolean/one_section.rs`).

## What

A wide cylinder (radius 1, height 3, about `z`) and a rod across it (radius
0.4, length 4, about `x` moved to `y = 0.3`), each with one seam. `W ∖ R` keeps
the section's loop at `x > 0` in three edges, because the wide wall's seam
crosses it. `W ∩ R` keeps the same loop whole, with one vertex. The pose is
`crossed` in `crates/topo/src/boolean/one_section_rows.rs`.

`Crosswise::arcs` answers `None` for the whole loop with each part, as it does
for any two edges on one section that overlap and do not share both ends. At
1e-9:

| Operation | Answer |
| --- | --- |
| `(W ∩ R) ∪ (W ∖ R)`, `(W ∩ R) ∖ (W ∖ R)` | `CurvedPierceUnsupported`, on the whole loop |
| `(W ∖ R) ∪ (W ∩ R)` | `GermEdgeCarrierUnsupported { closed: true }`, on the other loop |
| `(W ∖ R) ∖ (W ∩ R)` | builds |
| `(W ∖ R) ∩ (W ∩ R)` | empty, rightly |

The second is another cause. The loop at `x < 0` has one vertex in each
solid, and `sectors::closed_reach` reads each closed edge against the partner's
curved walls before anything asks whether the two are one.
`Crosswise::arcs` says that they are.

A torus and a rod across its tube refuse `CurvedPierceUnsupported` in 12 of 84
operations at 1e-9, on main at `c8dd1fbfa51` too. Its loops are in several
parts. Not traced to this.

## Cure

For the first, not prototyped: the section orders the feet of both edges'
ends, so it says where one edge's end falls inside the other, and the longer is
split there as at any vertex on an edge. For the second, `germ_loci` would ask
the record before `closed_reach`.

## Done when

The table's operations build with the right volumes in both orders at 1e-6,
1e-9 and 1.37e-12, and the torus's twelve build or have a row that says why.
