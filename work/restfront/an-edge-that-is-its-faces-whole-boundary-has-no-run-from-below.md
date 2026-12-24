---
id: an-edge-that-is-its-faces-whole-boundary-has-no-run-from-below
kind: issue
title: An edge that is a face's whole boundary but its own seam has no run from below, so its crease reads undecided
status: open
opened: 2026-12-23
priority: P3
cost: M
---


## What is read

Both bounds of `R`, the narrower face's run (`crates/topo/src/section_run.rs`,
`crates/topo/src/wedge_reach.rs`), are read off the face's boundary. A face
whose only edge is the one being read has no other boundary to read, so
the run is 0 from below, the parting Zero from below and a crease from
above, and check 4 refuses the straddle.

`crates/topo/src/edge_wedge.rs`,
`a_spline_wrap_edge_reaches_the_fold`, holds it: a spline tube closing at a
corner on its wrap edge, with no rims. The corner is a real crease and read
as one before the meter took the narrower face's run. The row now asserts
the refusal. The body is unfinished (no door builds a tube without rims);
with its rims the run is the way to them only where they bend, so whether
a finished tube of this shape reads its corner is not run.

## Wanted

A run from below off the surface: how far the face's section gets before
it comes back, as `a-run-straight-across-counts-the-boundary-behind-the-edge`
wants for a slit sphere.
