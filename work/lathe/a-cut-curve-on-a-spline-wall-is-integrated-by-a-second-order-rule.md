---
id: a-cut-curve-on-a-spline-wall-is-integrated-by-a-second-order-rule
kind: issue
title: The volume under a cut curve on a spline wall is integrated by a second-order rule, in rounds
status: open
opened: 2026-12-27
priority: P2
cost: M
---


The flux under a trimmed wall is the integral along its trim's edges. A
straight rim is read once along itself (`Strip`,
`crates/geom-brep/src/props/quad/strip.rs`). A curve that a cut leaves in the
wall still takes the midpoint rule on its chords, in pieces that double each
round (`chord_polygon_flux`, `props/quad/trimmed.rs`), and each piece bounds
its remainder by an enclosure of `f_uu` over its whole column.

## Measured

One wall for a whole circle (`lathe/loft-exact-wall` with PRs 11222 and
11224), three sections, cut in half by a plane along the axis. Instructions
of one measure of the volume, in thousand millions:

| | The measure | `chord_polygon_flux` | Of it, the `f_uu` columns |
|---|---|---|---|
| circle of two arcs | 13.1 | 6.8 | 4.7 |
| circle of one arc | 22.5 | 13.9 | 9.6 |

The rest is the polygon at each round, the chart's set-up at each call, and
the area.

## Two ways to take it off

- An edge's image is a polynomial over a weight on each of its spans. The
  flux under it, `∫ G(u(t), v(t))·u'(t) dt`, is a composition of the wall's
  rows with the image's, so it could be read by its series as a rim is. Its
  degree is the wall's times the image's, and a fitted image has many spans.
- A higher-order rule on the same pieces, with the same enclosures.
