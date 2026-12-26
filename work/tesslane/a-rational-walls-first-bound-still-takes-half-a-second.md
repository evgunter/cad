---
id: a-rational-walls-first-bound-still-takes-half-a-second
kind: issue
title: A rational wall's first bound still takes about half a second on a large leaf, and two seconds on one thread
status: open
opened: 2026-12-26
priority: P2
cost: M
---

## The finding

`geom_brep::patch_bound::chart_sups` holds a chart's bounds, so only a new
or changed wall pays for them. That first time is still what an edit of a
large lofted leaf waits for: two walls of 25 stations, 11264 cells,
take about 535 ms on 4 threads and 1860 ms on one (release). The same
leaf's triangles take 15 to 50 ms.

Nothing in it is unread. On one thread, of the 11264 cells' time:

| stage | ms |
|---|---|
| the first-order quotients' pieces | about 230 |
| the three second-order quotients' pieces | about 810 more |
| the five boxes read off them | about 400 |

The rest is the setup of each span cell and the reading's own overhead.
In instructions, most of it is `interval_transcendentals::DInterval`'s
add, multiply and divide.

## What would cut it

- **Fewer pieces.** The cost is one per piece, 256 to a knot span cell
  (`RATIONAL_CERT_SPLITS`). The mesh needs far fewer cells than that on a
  mild wall
  (`work/tesslane/rational-wall-cell-grid-costs-more-than-the-whole-patch-schedule.md`),
  so a bound that is refined only where the lattice asks for it would
  serve both rows. It moves meshes.
- **A lower degree where the weights vary along one axis only**, as the
  first-order quotients already have
  (`geom_core::spline::derivative`, `Homogeneous::first_raised`). It
  helps a loft of one section and not one whose arcs change from station
  to station. It moves meshes slightly.
