---
id: a-sketch-segment-is-lowered-to-a-carrier-in-two-places
kind: issue
title: A sketch segment is lowered to a carrier in two places, the plane instance's and the sweep's
status: open
opened: 2026-12-24
priority: P3
---

## What

Two functions turn a sketch segment into a carrier and its parameters:

- `SketchSpan::line` and `SketchSpan::arc`
  (`crates/geom-brep/src/curve_pair/plane.rs`), in the sketch's own
  coordinates;
- `placed_segment_spec_about` (`crates/sweep/src/swept.rs`), on a
  placement, with the edge's description.

Both start a line at its first vertex along its stored director over its
stored length. Both seam a circle at the arc's start, run it the way the
sweep goes, and take the parameters `(0, |Δθ|)`. Nothing holds the two to
one parametrization, so a change to one would leave a profile's meetings
and the swept edge's parameters disagreeing silently.

## What would close it

One lowering that both read, with the identity for the plane's placement.
The sweep's arc turns its placement's frame onto the start's direction
(`Placing::frame_onto`), registers the carrier's ends, and has a second
arm for a copy whose centre is fixed, so what can be shared is the frame,
the direction round and the parameters.
