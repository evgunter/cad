---
id: a-polygon-of-curved-segments-with-every-site-on-a-run-is-placed-by-nothing
kind: issue
title: A polygon of curved segments whose every site is on the run that divides its face is placed by nothing, and refuses at its last join
status: open
opened: 2026-12-25
priority: P1
cost: M
---

**Read in the code, and no body has been driven to it.**
`ChordJoiner::rehome_rings` (`crates/topo/src/chord_join.rs`) leaves a lone
strut on the run of a plane pending, to follow a ring already placed when
its own join comes. Where every site of a polygon is on the run there is
none, and `home_by_segments` asks the middles of its segments instead.
`boolean::join`'s `in_one_face` hands it a middle for a section of two planes
alone (`KindArm::Planar`), the middle of the chord between the two sites. A
polygon of arcs only, or one whose straight segments all read in band, stays
pending, and its last join refuses `RingHomingAmbiguous`
(`ChordJoiner::place_pending`), as it did before.

**What would reach it**: a round plug, its cylinder drawn as three or four
arcs, whose joints touch the sides of a frame's hole, flush with a plate.

**Done when** a segment on a conic hands in a point inside its own arc. The
arc is read when the segment is joined (`SegmentPair`, `Leave`), so the
reading has to come first, or be asked again then.

