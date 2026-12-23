---
id: the-census-reads-whether-two-planar-faces-interiors-meet-beside-the-outline-rule
kind: issue
title: Three readers certify whether two coplanar faces' interiors meet: planar_interiors_meet, arc_interiors_meet and outline_apart
status: open
opened: 2026-12-23
priority: P1
cost: M
refs: [a-shared-chart-areas-sign-is-undecided-at-a-sixteenth-of-the-tolerance-where-main-certifies]
---

Three readers certify one fact, whether two coplanar faces' interiors are
disjoint, and all are live:

- `census::planar_interiors_meet` (`crates/topo/src/census.rs`), on world
  faces: no vertex of either inside the other, no proper crossing, and no
  material shared by the two cones at a boundary touch.
- `geom_brep::outline_apart::interiors` (`crates/geom-brep/src/outline_apart.rs`), on
  oriented segments in a chart: every piece of either outline outside the
  other, or shared and walked the opposite way. The region door reads it.
- `census::arc_interiors_meet` (`crates/topo/src/census.rs`), on every
  edge's pieces between its meetings with the other boundary. It is the same
  rule as the second, with holes and arcs, so it is the closest to it.

The second takes no region or census type, so the census can ask it. What
it lacks for that:

- **Holes.** It reads outlines alone, and answers `Meet` for a region
  standing in the other's hole. The census's rules read every loop.
- **Facing.** The census reads pairs facing one way or against each other;
  the outline rule takes two outlines already walked interior on the left.
- **A chart.** The census reads world points.
- **Arcs.** Its edges are segments.

**Decided twice on one pair.** Where the region door proves two faces apart
and touching it refuses `TouchingBoundary`, whose words say the area is not
decidable, and `census::same_side_overlap` then decides the same fact by the
census's own rule. The door's answer is a sign, so handing the proof on
means answering `ChartOverlap::Empty` for a touch: no area is shared. That
also turns a declared patch on such a pair from refused as unreadable
(`tests/m9_c1_rest_face_rung.rs`, `pair_declined`) into a stale record, so
it is a choice about what a user is told, and is not made here.

**The containment reading sits above the rule that uses it.**
`chart_region::point_in_polygon` is `topo`'s and the rule is `geom-brep`'s,
so the rule takes it as a closure. It moves down with the fold.

**What done is.** One rule, asked by all three, with the census's rows for a
brick in a hole green on it.
