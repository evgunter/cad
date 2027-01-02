---
id: a-polygon-of-curved-segments-with-every-site-on-a-run-is-placed-by-nothing
kind: issue
title: A polygon of curved segments whose every site is on the run that divides its face is placed by nothing, and refuses
status: dispatched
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
its corners on a side of the frame's hole, flush with a plate. Of the
generator's documents 0 to 300, 26 operations of 12 documents refuse so, each
on main as well. Whether one does follows the order of the join's segments
(the review built some of them in drawn orders).

    // Prisms along z: (corner, bulge of the side after it), z.
    let hole = ([(0.680, 1.337), (-1.498, -0.079), (0.818, -1.258)], [0., 0., -0.06], (0., 3.));
    let frame = ([(0.870, 2.237), (-2.372, -0.365), (1.502, -1.872)], [0.; 3], (1., 1.5));
    let plug = ([(-0.670, 0.459), (-0.340, -0.668), (0.671, 0.035)], [0.15, -0.1, -0.1], (1., 1.5));
    // frame - hole, united with plug, then with a plate over all of it, z 0.5 to 1.5.

(Rounded here: `REVIEW_SHOW=1` prints the numbers whole.)

**A document that builds can refuse so in another order**: `arcplug` 6014 and
6019, lump ∪ plate, both with plugs all of arcs, build in the list's own order
and refuse in one drawn order of six. So an edit that changes the order alone
can turn a build into this refusal.

**A round peg in a square hole meets it**: a frame and a peg that touches all four sides, one solid under a lid, stood on
a plate. Where every arc of the peg ends on a touch (2 or 4 arcs), the union refuses in both orders: 46 of 101 drawn.
With 3 arcs it builds. The document: `EACH=1 round_count 32 33` on `boxfinish/probe-round-plug-in-a-square-hole`.

**Done when** a segment on a conic hands in a point inside its own arc. The
arc is read when the segment is joined (`SegmentPair`, `Leave`), so the
reading has to come first, or be asked again then.
