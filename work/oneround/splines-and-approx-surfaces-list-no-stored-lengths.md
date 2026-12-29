---
id: splines-and-approx-surfaces-list-no-stored-lengths
kind: issue
title: Splines and approximated surfaces list no stored lengths, and the box need not bound a spline's control net over a short span
status: open
opened: 2026-12-19
---


Filed by ONEROUND's admission-floor unit (PR 9580) at its fix pass 1,
on review 1's n3.

`geom::Surface::stored_extent` and `geom::Curve3::stored_extent`
(`crates/geom/src/cover/stored.rs`) list nothing for `Surface::Nurbs`,
`Surface::Approx`, `Curve3::Nurbs` and `Curve3::Periodic`. The module doc
argued that a spline's control net is its cover's hull, so the session
box bounds it. That holds of the whole net, but the box is asked of a
carrier over the piece's stated span: a single-span spline used over a
short part of its range has control points its span's cover need not
hold, and every one of them enters each evaluation. Nobody has built the
case. The module doc now says so instead of the argument.

`ApproxSurface`'s description (`crates/geom/src/surfaces/approx.rs`,
`SurfaceDescription`) has one inhabitant, `Offset { base, d }`: a NURBS
base, which stores its control net, and the offset distance `d`, a
length the door does not ask.

**A reader that rests on this (2026-12-24, SCALAR).**
`topo::spline_trim::side` reads which side of a spline face its loops
bound, and at `f64` it charges no rounding (`[simple.conditioned]`). Where a
loop's chart coordinates are coarser than ε it may read either way: a
triangle 1e7 m long did, at ε 1.4e-12. The session box, asked at the finish,
keeps such a loop off a finished body. Nothing keeps out a face inside the
box whose own net reaches that far past it, since the chart's coordinates
round at the net's extent and not at the face's.

**What builds on it today (2026-12-27, the profile far-arcs unit).** An
arc's own radius is asked against the bound by a profile and by a body's
faces and edges, but a rail is not: `sweep_body` along
`segment_curve(Arc)` builds at every radius tried, half to 1,000 times the
bound, at ε 1.37e-12, 1e-9 and 1e-6. The arc reaches the sweep as a spline
rail, which lists no stored lengths. The same arc in a profile, extruded,
lofted, revolved or swept, builds at half the bound and is refused from
the bound up.

## What would close it

Either list the lengths these carriers store (each control point's
distance from the box's centre, or the net's hull's; the offset's `|d|`)
and ask them at the door, or show that the box is asked of the whole net
wherever a spline is a carrier, and say so in the module doc. A row:
a single-span cubic whose span is a short stretch near the box's centre
with a control point past the reach.
