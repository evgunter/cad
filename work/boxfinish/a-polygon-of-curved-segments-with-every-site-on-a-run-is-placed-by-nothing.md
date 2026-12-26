---
id: a-polygon-of-curved-segments-with-every-site-on-a-run-is-placed-by-nothing
kind: issue
title: A polygon of curved segments whose every site is on the run that divides its face is placed by nothing, and refuses
status: open
opened: 2026-12-25
priority: P1
cost: M
---

`ChordJoiner::rehome_rings` (`crates/topo/src/chord_join.rs`) places a ring on
the run of a plane by a ring already placed that the segments still to be
joined connect it to. Where every site of a polygon is on the run there is
none, and the middles of its segments are asked instead. `boolean::join`'s
`still_to_join` hands one in for a section of two planes alone
(`KindArm::Planar`), the middle of the chord between the two sites. So a polygon
of arcs only refuses `RingHomingAmbiguous` at the division.

**What reaches it** (review of PR 11263, `ring_hunt arcplug 48` on
`review/ring-goes-with-its-partner`): a plug of three arcs in a frame, each of
its corners on a side of the frame's hole, flush with a plate. MEASURE

**Done when** a segment on a conic hands in a point inside its own arc. The
arc is read when the segment is joined (`SegmentPair`, `Leave`), so the
reading has to come first, or be asked again then.
