---
id: an-edge-standing-on-a-face-by-its-end-refuses-a-record-that-it-lies-there
kind: issue
title: An edge that rises off a face from its own end inside it is refused in band of lying there, at slopes up to 80 degrees
status: open
opened: 2026-12-26
priority: P3
cost: M
---


Found while closing
`cleavetail/a-bodys-edge-ending-at-its-own-walls-corner-refuses-the-ops-behind-its-touch`.
Measured on a unit brick's top with `RecordConfirm::edge_face_meets` (`f64`), alike
at ε 1e-9, 1e-6 and 1.4e-12 where the closing row's test reads it.

A line edge that has one end on a planar face, inside it, and rises off the plane
at a sine `s` lies on the plane, within the band's zero, over a run of `ε/s`
(`on_plane`, `crates/topo/src/census.rs`). `run_in_plane_face` holds that run's
*length* against the band, so:

- at a slope of up to about 5.7° the run is past `Kε` and the edge lies in the face;
- from 6° to 80° it is between `ε` and `Kε`, and a record of the edge in the face is
  refused in band (`SpanGap`);
- standing upright it is `ε`, and the record is stale.

An edge at 60° to a face lies along none of it: its end rests there. The refusal
is typed and safe, but it asks for a decision that is not close. Going down into
the material reads stale at every slope, and at the face's boundary only the
bearings that go over the face refuse, with those along a corner's own two sides.

Wanted: a margin that says what "leaves at a slight angle" means (the sine, or the
run's length against something other than the band), which is a choice and not a
repair. No op is known to reach it: the random family of the closed row (880 ops)
does not.
