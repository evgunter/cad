---
id: a-cone-section-off-its-value-has-no-point-to-place-a-ring-by
kind: issue
title: A ring whose every site is on a run is placed by no segment that is a section of a plane and a cone within the band of its apex
status: open
opened: 2026-12-28
priority: P2
cost: E
---

`boolean::join`'s `point_to_come` gives a point inside each segment still to be joined, by which
`ChordJoiner::rehome_rings` places a ring whose every site is on the run that divides its face. It gives one for a
segment along an edge, on a carried component, or of two planes. It gives none for a section inside a face of each solid
that the join reads off the pair's kinds (`KindArm::PlaneWall`, `KindArm::WallPlane`): a plane and a cone whose section
the table holds off its value (`held_off_the_value`), within the band of the plane through the apex.

**No document is known to ask.** None of the first 300 of `arcplug`, nor 48, 6014 and 6019 in 24 orders each, nor a round
plug of two to six arcs in a square hole, reached one. The ring would refuse `RingHomingAmbiguous`.

**What would bring it back**: a document that refuses so with such a section among its segments. Two chords through a
cone's apex, near a run through both ends of one, would be the place to look. Such a section that is not refused is
straight (`face_pair_straight`), so the chord's own point may be all it takes.
