---
id: two-cones-a-strip-apart-along-parallel-rulings-spend-the-pair-budget-for-want-of-a-direction-across
kind: issue
title: Two cone faces two hundred ε apart along parallel rulings spend the pair budget: none of the five directions the support reading tries is the one across the strip between them
status: open
opened: 2026-12-24
priority: P2
cost: M
refs: [10333]
---

## Finding

`rounded_outlines_at_their_limits_chamfer_whole` (`sweep`), asked with the
at-rest gate on (`embedgate/gate` at `c1bfb42c3c`, ε 1e-9), stops on two
cone faces of the chamfer that share no edge and no vertex. Each is a
quarter of a cone ending on a ruling. The two rulings are parallel, 0.1414
long and 2e-7 apart, the width of the plane strip between two arcs.

At depth 41, 2456 cell pairs are left, all along the two rulings: cells
3e-4 to 1.5e-3, their boxes 0 to 1.5e-3 apart. The two are apart by 200 ε
everywhere, so this is what the walk costs and not a separator it lacks.

- **Boxes** part such a pair only at cells of about 2e-7.
- **The support reading** (`support_separation` in
  `crates/topo/src/clearance.rs`) tries the two cells' normals, the line
  between their centres, and the two axes. Both normals are square to the
  direction across the strip, and the line between two cells set along the
  rulings runs mostly along them.
- **`searched_separation`** looks for a better direction, and only at the
  depth floor (`search` in `apart_by_support`). The pair budget runs out
  first.

PR 10438, at an earlier head than its present one, did not free it, nor
did a fact of the shared edges. PR 10333 is of pairs near shared edges; it was not tried.

## What a fix needs

A lower bound along a direction holds for any direction, so only the cost is
in question. Each cone's extreme across the strip is at its own ruling, so
that direction should part the pair at large cells (read off the geometry,
not tried). Two ways to come by it, both to be measured:

- `searched_separation`, or one step of it from the best of the five, once a
  pair has been halved some number of times, the direction it finds handed on
  to the halves;
- the line between the centres less its part along both cells' long axis.

Measure splits and seconds on this body, and on topo's fast set and the tour
the cells asked, the supports read and the seconds. A row pins the split
count of this body.
