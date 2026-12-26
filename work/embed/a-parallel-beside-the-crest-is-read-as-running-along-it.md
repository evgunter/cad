---
id: a-parallel-beside-the-crest-is-read-as-running-along-it
kind: issue
title: A parallel leg beside a torus's top circle is read as running along it, so a station well off the trim gets no side
status: closed
opened: 2026-12-24
closed: 2026-12-24
pr: 10580
priority: P1
cost: H
parent: the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band
---

Found by the hunt for valid bodies that the rest ask (PR 10220) refuses: a
donut parted at its top and bottom circles, a rod through its tube a little off
the tube's centre. The ask took 70 s in place of 10 at 20 mm.

**What was wrong.** A torus face's point door
(`torus_region::TorusFaceRegion::contains`) walks paths of parallels and
meridians. A parallel leg was read against a parallel edge by the height of the
one over the other's plane. By the torus's top and bottom circles that height is
second order in the distance: a point `1.1e-8` m past the top circle of a 5 mm
tube is `1e-14` m under its plane, and its leg was taken to run along the edge,
which grazes. So no path that starts along a parallel answered there.

Where a section leaves the corner nearly along the meridian (the rod crosses the
top circle nearly square: 1.6 degrees off in that body, 10 with the rod on the
tube's centre), the meridian through the point passes the corner in band as
well. Then no path of the schedule answers. A station 11 to 33 times the placing
band off the trim read `Undecided`, at the price of all 100 paths, half a second
at 20 mm and 1.5 s at 2 m. `Feet::off_face` goes on along the edge until a
station has a side, and a head asked each of them twice.

**What mends it.**
- A round leg reads a circle edge about its own axis by the distance between the
  two circles (`Round::clear_of`, `region::circles_apart`): past twice the band
  it is no meeting. It holds on a cone's, a cylinder's and a sphere's round legs too.
- A side asked again of one station is answered from the memo
  (`RegionMemo::side`).

**Rows**: `torus_region::tests::a_point_past_the_crest_beside_a_corner_reads_its_side_at_once`
(the side, which was refused, and that the fifth path gives it),
`torus_region::tests::a_parallel_edge_is_read_by_its_distance_from_a_parallel_leg`,
`region::tests::two_circles_are_never_nearer_than_they_are_said_to_be`,
`torus_region::tests::a_leg_slips_through_no_corner_beside_an_edge_off_the_torus`
(why twice the band, and not once).
