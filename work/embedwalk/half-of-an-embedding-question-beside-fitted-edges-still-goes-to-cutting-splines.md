---
id: half-of-an-embedding-question-beside-fitted-edges-still-goes-to-cutting-splines
kind: issue
title: About half of an embedding question beside fitted edges still goes to cutting splines, in two places
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## Finding

From EMBEDGATE, 2026-12-29 (f64, ε 1e-9, opt-level 1), with every chart range
of an edge held (PR 12091). Three bodies profiled for a minute each: a ball
centred outside a cylinder wall, a cone against a ball on its flank, a thin rod
by a ball's pole (`crates/mesh/tests/spline_section_trims.rs`). 50 to 57% of
the question's samples restrict a spline. Where, as a share of the question:

| | ball outside | cone | thin rod |
|---|---|---|---|
| the shared edge's own curve (`injective::edge_piece`, `pieces_parted`) | 30% | 45% | 25% |
| an edge piece's distance to a face (`clearance::part_distance::distance_to_face`) | 9% | 2% | 24% |

The rest is spread over the edges' chart rows and the face's boundary.

- **The shared edge's curve** keeps every range it reads already
  (`geom::NurbsCurve3::with_span_memo`), so these are first readings: the two
  ends of the shared piece are narrowed by up to twenty halvings each, and the
  derivative over a piece cut every whole span in it. Narrowing less moves the
  splits by up to 12% and saves little. Each range is cut at less cost since,
  to the same bits (PR 12112): the asks of these three bodies take 65 s for 82,
  55 for 76 and 128 for 154.
- **The distance** cuts through `Curve3::cover_over` and `NurbsCurve3`'s two
  readings. Branch `embedgate/a-question-reads-each-faces-edges-once` keeps the
  hull of a window's pieces, and its lane goes on with what misses.

## What would close it

That branch in, and the three bodies profiled again.
