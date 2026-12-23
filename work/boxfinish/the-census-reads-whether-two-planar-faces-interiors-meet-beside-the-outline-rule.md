---
id: the-census-reads-whether-two-planar-faces-interiors-meet-beside-the-outline-rule
kind: issue
title: planar_interiors_meet and outline_apart certify one fact by two rules
status: open
opened: 2026-12-23
priority: P1
cost: M
refs: [a-shared-chart-areas-sign-is-undecided-at-a-sixteenth-of-the-tolerance-where-main-certifies]
---

Two rules certify one fact, that two coplanar polygons bound disjoint
interiors, and both are live:

- `census::planar_interiors_meet` (`crates/topo/src/census.rs`), on world
  faces: no vertex of either inside the other, no proper crossing, and no
  material shared by the two cones at a boundary touch.
- `geom_brep::outline_apart::interiors` (`crates/geom-brep/src/outline_apart.rs`), on
  oriented segments in a chart: every piece of either outline outside the
  other, or shared and walked the opposite way. The region door reads it.

The second takes no region or census type, so the census can ask it. What
it lacks for that:

- **Holes.** It reads outlines alone, and answers `Unproven` for a region
  standing in the other's hole. The census's rule reads every loop.
- **Facing.** The census reads pairs facing one way or against each other;
  the outline rule takes two outlines already walked interior on the left.
- **A chart.** The census reads world points.

**What done is.** One rule, asked by both, with the census's rows for a
brick in a hole green on it.
