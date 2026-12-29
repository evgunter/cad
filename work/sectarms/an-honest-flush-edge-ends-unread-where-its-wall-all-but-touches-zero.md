---
id: an-honest-flush-edge-ends-unread-where-its-wall-all-but-touches-zero
kind: issue
title: A sound flush edge ends unread where its wall leaves the edge at a high order or all but turns
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Found by the review of the fold along a flush edge (PR 11649's lane).

## What

`contact::sides_along` (`crates/geom-brep/src/contact.rs`) reads which way two flush
faces leave their edge, over the whole of it. Three kinds of sound edge that were
marked `Seam` end at `WedgeRung::Span` with it. Tier 3 lets each stand, unmarked, so
no body is refused.

- **A chart that comes to a point at an end to order 3 or 4.** `Sides::first` divides
  out two orders at most.
- **A chart that comes to a point to order 2, with the coefficient there off zero by
  about 0.3 ε or more** (0.1 to 0.2 ε where every coefficient is off). What is left
  after the division still changes sign beside the end.
- **A chart whose normal touches zero inside the edge, or clears it by up to some
  100 ε.** No halving within `DEPTH` bounds it off zero.

## What would cure it

The first is a bound on how many orders are divided out. The other two need a
reading that says "the chart leaves the edge by less than the band here", and lets
the pieces beside it answer for the place, as the end's own zero does.
