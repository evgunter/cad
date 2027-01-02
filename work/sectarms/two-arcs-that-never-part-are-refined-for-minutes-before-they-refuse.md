---
id: two-arcs-that-never-part-are-refined-for-minutes-before-they-refuse
kind: issue
title: Two arcs of a section that never part are refined for minutes before they refuse PadsMeet
status: open
opened: 2026-12-28
priority: P2
---

`apart` (`crates/geom-brep/src/pair_section/cells.rs`) halves the cells of
two arcs that meet until they part, the pair stalls, or the halvings pass
`REFINE_PER_CELL`, sixteen for each cell the section began with. Where every
round clears some cells and never all, the pair does not stall and only the
work bound ends it. The bound grows with the section, and the time grows
faster than the bound.

Two lines crossing at a right angle on the flat wall of the crate's cell rows,
against the plane that wall lies in, so that no cell is cleared by the
partner; the band escalates at 5e-3; optimised at level 1 with debug
assertions, on main at 0a429e6f53a, one run each on a machine that was also
building:

| Lines' rung | Cells at first | Cells at the end | Time | Ends on |
| --- | --- | --- | --- | --- |
| 1e-2 | 4,096 | 43,924 | 4.4 s | `PadsStop::Work` |
| 3e-3 | 32,768 | 409,668 | 371 s | `PadsStop::Work` |

The pose is a row's own: a partner that lies in the wall is not marched, so
no solid is known to reach it. Two true branches that cross without a node
the listing names would.

## Done when

A pair that ends on the work bound does so within some ten seconds, or the
bound is shown to be out of reach of any section the march lists.
