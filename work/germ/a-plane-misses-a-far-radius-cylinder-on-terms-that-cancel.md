---
id: a-plane-misses-a-far-radius-cylinder-on-terms-that-cancel
kind: issue
title: trace::plane_misses reads a parallel cylinder's miss as |(origin − point)·n| − radius, two far terms cancelling uncharged
status: closed
opened: 2026-11-23
closed: 2026-12-25
branch: lever/plane-misses
priority: P2
cost: M
refs: [7553]
---


Filed by GERM's `germ/harmonic-belly` lane (PR 7553), from the review's correction of its sweep table.

## Finding

`topo::boolean::trace::plane_misses` (`crates/topo/src/boolean/trace.rs`) decides `trace_plane_misses` on `off(anchor, reach)`, which is `|(anchor − point)·normal| − reach`. That is two plain terms:
- **The offset** `(anchor − point)·normal` is a plain dot, not `geom::plane_offset` (`difference_dot`). With the anchor stored far along the plane from `point`, it rounds at `u` of that distance.
- **The parallel cylinder's arm**, `off(origin, radius)`, cancels two terms of the radius's size when the radius is far and the plane grazes the wall. The offset of the cylinder's axis and its radius are then both about `far`, while their difference is of the band's order.

So the miss is read at `u·far`, uncharged: it can be definite on a gap within the band, or against its exact sign. This is the same class as the far-centred conic's belly that PR 7553 re-poses. PR 7553's sweep table first called this site "a stored radius against an offset, nothing of a conic's size cancels". That was wrong for a far radius: the radius is stored exactly, but the offset it is compared with is about `far` and rounded.

## Settles when

The miss is read to its own digits: the offset through `plane_offset`, and `|d| − r` as `(d² − r²)/(|d| + r)` with `d² − r²` formed exactly, or about a point of the wall nearest the plane. A row at ε 1e-12 must show it: a cylinder of radius 1e4 to 1e6, its axis parallel to a plane grazing its wall, gap within ±2× the escalation, judged exactly on the stored data, 0 wrong.

## Closed (2026-12-25, LEVER `lever/plane-misses`)

`plane_misses` reads both terms as posed readings of the lengths stored, and the admission rule bounds what they lose (`crates/geom-core/README.md`, "The run's admission rule" and "Stored lengths", written after this row was filed). The offset is `geom::plane_offset`. The distance less the radius is a sum of lengths, dividing by nothing.

**It does not form `d² − r²` exactly, as "Settles when" asked.** The digits that would win are not in what the door is handed: the plane's normal is an image through the sketch's map, rounded, so the distance is known to about `u·r` however it is subtracted. What holds instead is that a carrier whose radius loses more than the headroom `(K − 1)·ε` is not admitted (`geom_brep::session_box`). At ε 1e-12 with K = 10 no run is admitted at all (the least is 1.37e-12), and there the longest stored extent admitted is the session box's, 1e3, so the radii of 1e4 to 1e6 that this row names are refused before they are read.

Rows, in `topo`, at ε 1e-9, 1e-6 and 1.37e-12:

- `boolean::trace::past_meeting_rows::the_past_meeting_family_holds_its_reading_within_the_floor_at_the_diagonal`: the `f64` value within the floor of both ends of its `Interval` enclosure, for random carriers up to the longest admitted.
- `a_plane_grazing_a_far_cylinder_is_read_by_its_gap`: radii up to half the longest admitted (about 3.6e5 at ε 1e-9), gaps from −2Kε to 3Kε. A gap within ε is never shown to be a miss, and one of 2Kε or more always is.
