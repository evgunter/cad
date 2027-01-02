---
id: an-outline-with-arcs-is-measured-and-walked-in-two-places-each
kind: issue
title: An outline with arcs has its area, its point walk and its arc pairs each written twice
status: open
opened: 2026-12-29
priority: P3
cost: M
---

The chart's region door reads an outline of segments and arcs since 2026-12-29
(`geom_brep::outline::Outline`). Two older readers hold the same outline in
their own form, so each of these is written twice. No answer is known to differ.

- **The area of a loop with arcs.** `Outline::measures`
  (`crates/geom-brep/src/outline.rs`) and `SectionPolygon::area`
  (`crates/topo/src/splitting/section.rs`) both take the shoelace of the corners
  and, for each arc, `(a × b)(x − sin x)`. The second reads the last factor
  through `geom_brep::props::chord_bulge`. One function of the corners and the
  arcs would serve both.
- **The walk of a point against a loop with arcs.** `point_in_outline`
  (`crates/topo/src/chart_region.rs`) works in the chart, and `carrier_walk`
  (`crates/topo/src/containment.rs`) in space. The ray search
  (`ray_walk::walk`) and the crossings of an arc (`arc_crossings`) are shared
  already. The passes over the edges are not, nor is what is said at the
  boundary: the chart's walk says undecided where the other says `OnBoundary`.
- **The meeting of two arcs.** `outline_apart::pair`
  (`crates/geom-brep/src/outline_apart.rs`) and `arc_pair_crossings`
  (`crates/topo/src/chart_region.rs`) each turn `geom`'s answer for two arcs
  into their own terms. One asks whether the outlines are apart and the other
  counts how each runs over the other, so the answers differ by purpose, and the
  cases do not.
- **A corner of a flat face, seen from a touch.** `cleared_corner` and
  `cleared_fan` (`crates/topo/src/link.rs`) both take the whole sector between
  the two edges that hold the point. The first is of a face with an arc, whose
  other edges `FaceSector::cleared` measures, and the second of a polygon, where
  it is the second rung after the part that the point sees (`Faces::in_turn`). A
  face with an arc has one rung.
- **The rows of `chart_region`'s own tests ask bare polygons** through
  `of_polygons`, a test module with the names of the readings that take an
  outline. The rows could draw an `Outline` themselves.
- **Names that still say polygon** in `chart_region.rs`, for what is an outline
  with arcs or without.
