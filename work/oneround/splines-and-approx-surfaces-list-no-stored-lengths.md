---
id: splines-and-approx-surfaces-list-no-stored-lengths
kind: issue
title: Splines and approximated surfaces list no stored lengths, and the box need not bound a spline's control net over a short span
status: open
opened: 2026-12-19
---


Filed by ONEROUND's admission-floor unit (PR 9580) at its fix pass 1,
on review 1's n3.

`geom::Surface::stored_lengths` and `geom::Curve3::stored_lengths`
(`crates/geom/src/stored_lengths.rs`) list nothing for `Surface::Nurbs`,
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

## What would close it

Either list the lengths these carriers store (each control point's
distance from the box's centre, or the net's hull's; the offset's `|d|`)
and ask them at the door, or show that the box is asked of the whole net
wherever a spline is a carrier, and say so in the module doc. A row:
a single-span cubic whose span is a short stretch near the box's centre
with a control point past the reach.
