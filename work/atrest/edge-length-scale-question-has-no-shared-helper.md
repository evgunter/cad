---
id: edge-length-scale-question-has-no-shared-helper
kind: issue
title: chart_region::edge_lengths and sector_shape still ask by hand whether a length is an ordinary number, beside Vec3::checked_length
status: open
opened: 2026-10-24
priority: P4
cost: E
---

From the review of PR 5654. "Is this edge's length an ordinary number?"
has a home now, `Vec3::checked_length` and its siblings
(`crates/geom-core/src/linalg/vec.rs`), and the census's chord reads it.
Two doors still spell the question by hand:

- `edge_lengths` (`crates/topo/src/chart_region.rs`) asks `is_bounded`
  and `is_underflowed_length`, and refuses `ChartRegionError::EdgeScale`.
- `sector_shape` (`crates/geom-brep/src/sector_shape.rs`) refuses
  `SectorFault::NonFiniteChord` and `UnderflowedChord`.

Route both through the home, so that the three agree at an interval
scalar on an enclosure that reaches ∞, with one recourse wording that
carries the bounds (about 1e154 m and 1e-162 m).
