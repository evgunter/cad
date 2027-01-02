---
id: a-flat-face-standing-in-anothers-hole-is-refused-by-the-region-door
kind: issue
title: A flat face that stands wholly inside another's hole is refused by the region door, not read as sharing nothing
status: open
opened: 2026-12-25
priority: P3
cost: M
---

Two faces on one plane, one standing wholly inside the other's hole, share
nothing. `crates/topo/src/chart_region.rs` `shared_area` refuses them with a
`ChartRegionRead::Area` margin: `geom_brep::outline_apart` reads the two outer
outlines alone, which meet, and says so in its docs ("Holes are not read").
The walk's hole-deducted bound is negative there, and the interior witness
finds no point. The same is so of polygons and of outlines with arcs.

Measured by `crates/topo/src/chart_region_arc_rows.rs`
`random_faces_with_arcs_are_read_right` (its refusals with the witness, all of
this kind). In the census such a pair stays `Undecided::MayOverlap` unless
the reading of the two interiors (`shared_interior`) answers for it.

**What would settle it.** The outline rule read of the inner outline against
the hole's loop walked backwards, which is a simple outline whose inside is the
hole: every piece of the inner outline inside it, and none of the hole's loop
inside the inner outline, is a face with nothing in common.
