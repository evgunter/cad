---
id: a-pole-whose-second-control-row-says-no-direction-reads-no-normal
kind: issue
title: A spline wall's pole whose second control row says no direction reads no normal
status: open
opened: 2026-12-29
priority: P3
cost: E
---

`geom_brep`'s `collapsed_normal` reads the normal at a spline chart's collapsed
side off the net's second row, which gives the surface's first order there. It
refuses, as a pole with no one normal, where that row says no direction though
the surface may have a tangent plane:

- **the second row is on the pole too**, so the first derivative across the side
  is zero and the limit lies in a further row;
- **the second row's rays are not told apart** by more than the band, as where
  the meridian's first knot span is so short that the row stands within the band
  of the pole (`SideRead::PoleOpens`), or a chart slows to a stop there;
- **a part of the side has one ray**, where the chart does not turn with its
  parameter for a span.

No producer in the tree writes such a wall today: a revolved spline meridian
whose first two control points are one point is the likeliest, by import.

**A fix to check.** Read the first row that is off the pole. The limit is the
same cone of products, of that row's rays, where every row under it is the
pole's one point; a row partly on the pole has no such reading.
