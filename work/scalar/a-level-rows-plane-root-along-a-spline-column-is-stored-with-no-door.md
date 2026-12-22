---
id: a-level-rows-plane-root-along-a-spline-column-is-stored-with-no-door
kind: issue
title: offset_derive::level_row stores a plane x spline-column root found by an f64 bisect with no door
status: open
opened: 2026-12-14
priority: P2
cost: M
parent: from-computed-claims-a-zero-tangent-at-a-dual
refs: [stored-solved-values-whose-check-differs-in-kind-are-not-behind-the-door]
---

Found by `stored-solved-values-whose-check-differs-in-kind-are-not-behind-the-door` (PR 9200, its "Owed: the level-row sibling"). `topo`'s `offset_derive::level_row` finds where a plane meets a spline column with `boundary_section` and the `f64` `bisect`. It stores that root as `LevelRow { at }`, the chart coordinate the row is extracted at, and no door admits it. Since PR 9200, `plane_spline_root` serves only the corner, so this is the one plane x spline crossing that still stores a root by hand.

It is not the corner's question:
- It needs every root along the column. One root is the row; two or more refuse.
- The root is the coordinate the row is extracted at exactly: a boundary row is held bit for bit at its own coordinate.

So it takes the crossing table's whole answer (found meetings, carried end roots, windows), and stores each root through `geom_core::solved::decide_admit` with the search's enclosure, as DL5.2 admits every searched value. It does not take `plane_spline_root`'s nearest root.

P2: the lane is concrete at `f64` today, and no row is known to answer wrong. DL5.2 still names it as a searched value stored outside the door.

