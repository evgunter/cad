---
id: ring-paths-conic-arc-floor-is-a-second-spelling-of-the-covers-near
kind: issue
title: ring_path's ConicArc::distance_floor is a second reading of a conic arc's nearest distance beside the cover's
status: closed
priority: P3
cost: C
opened: 2026-11-14
closed: 2026-12-24
---


`topo` `ring_path::ConicArc::distance_floor` (ring_path.rs, near line
1772) bounds the distance from a point to a conic arc as the circle of
radius `b` over the span less `|a − b|`. The cover's `Arc::near`
(`crates/geom/src/cover.rs`) answers the same question, tighter: the
circle of the mean radius less half the semi-axes' difference, met with
the conic's annulus. `splitting::containment::arc_distance_floor` moved
onto the cover in `cover-kind-match-gate`; ring_path's own reader
(`Margin::of(charge(conic.distance_floor(mid) - half, slack))`, near
line 1923) and its rows (`ring_path/arc_floor_rows.rs`) still read the
second spelling. Read the arc's cover (`crate::cover::arc_cover`) there.
The kind-match gate cannot see it: the method dispatches on no kind.
(boxes-cover7 lane)

## Closed (2026-12-24, `boxes/cover-leftovers`)

`ConicArc::distance_floor` (`crates/topo/src/ring_path.rs`) has no reading
of its own left: an ellipse's arc reads its cover's nearest
(`crate::cover::arc_cover`), and a circle's stays on
`geom::Curve3::distance_within`, which it read before, as
`sphere_region`'s `clearance` splits the two. Both are floors under the
arc's distance, so no segment that meets the arc is read apart from it.

**A circle does not move onto the cover, as this row asked**: over a box, the
cover of a very short arc, or of one a very short gap from a whole turn,
reads zero past the arc's end, where `distance_within` reads the distance
(`arc_floor_rows::a_very_short_arcs_floor_is_read_to_a_tenth_of_a_zero` goes
red on the swap). That is the cover's own defect:
`a-circle-arcs-cover-loses-a-point-past-the-end-of-a-very-short-arc`. When it
is fixed, the circle arm can go.

**An ellipse's bound is not tighter everywhere, as this row says.** On one
held at its centre the cover is never lower than the old floor. On one held
on its arc (`Cover::arc_of`, later than this row) it is read off four chords
less their bulges, and over a long arc it can be lower: of 20,000 random
points and segment half-lengths against each arc, those only the old floor
cleared were 1 at 0.8 rad, 86 at 3.1 rad and 327 at a whole turn, against
about 4,300 that only the cover clears. Such a segment is not read apart and
goes on to the crossing reading: weaker, never wrong.

**What moved.** Every reading the default-profile sets of `topo` and `sweep`
take was read both ways (1,243 of them, 18 on ellipses, all at `f64`; the
nightly slow set was not): one verdict moves, in the row
`a_segment_from_an_arcs_plane_off_the_arc_meets_it_nowhere`, from not apart
to apart, and the row's own answer (the path meets the arc nowhere) confirms
it.
