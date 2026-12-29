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
faces leave their edge, over the whole of it. Some kinds of sound edge that were
marked `Seam` end at `WedgeRung::Span` with it. Tier 3 lets each stand, unmarked, so
no body is refused.

- **A chart that comes to a point at an end to order 3 or 4.** `Sides::first` divides
  out two orders at most.
- **A chart that comes to a point to order 2, with the coefficient there off zero by
  about 0.3 ε or more** (0.1 to 0.2 ε where every coefficient is off). What is left
  after the division still changes sign beside the end.
- **A chart whose normal touches zero inside the edge, or clears it by up to some
  100 ε.** No halving within `DEPTH` bounds it off zero.
- **A chart that comes to a point at one end, all but exactly, where the other end is
  light or slow.** What is taken for zero at an end is measured over the least
  weights and the least speed on the whole of the first piece, so the far end counts
  against it. At ε 1e-9, for a point whose coefficient is off zero:

  | Off by | The far end | |
  |---|---|---|
  | 1e-16 | weighs 1e-3 or less | unread |
  | 1e-14 | weighs 1e-2 or less | unread |
  | 0.1 ε | weighs 0.1 or less, or runs at 1e-2 of the speed | unread |

- **A chart that comes to a point exactly, on a quadratic edge that bends by 150° in
  one knot span.** By 120° it is read. An edge with no such point is read at any bend
  tried, up to 170°.

A chart whose normal turns over beside such an end, but lies the wrong way nowhere
past the band, is unread as well, and is no fold.

## What would cure it

The first is a bound on how many orders are divided out. The last two are a bound on
what is left out nearer the end than the whole first piece: `(1 − x)ⁿ` takes most of
it away before the far end counts. The other two need a
reading that says "the chart leaves the edge by less than the band here", and lets
the pieces beside it answer for the place, as the end's own zero does.
