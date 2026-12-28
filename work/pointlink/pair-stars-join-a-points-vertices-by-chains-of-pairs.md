---
id: pair-stars-join-a-points-vertices-by-chains-of-pairs
kind: issue
title: PairStars joins the vertices of one point by chains of pairs, and never asks whether one point holds them all
status: open
opened: 2026-12-27
priority: P3
cost: E
---

`PairStars::of` (`crates/topo/src/boolean/sectors.rs`) gathers the vertices of
one point by joining the pairs that were decided to be one point, in chains.
Nothing then asks whether one point holds them all, as DESIGN
`[verdicts.closeness]` requires: a near b and b near c does not make a near c.
Found by reading, by a designer of what a point holds. No pose is known.

**What to do**: ask it once where the chain closes, by the reader that other
gathers of points use, and refuse typed where the ends are not one point.
