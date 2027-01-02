---
id: a-point-at-the-centre-of-a-nearly-closed-ring-refuses-far-from-every-face
kind: issue
title: Point-in-solid refuses at the centre of a ring whose tube nearly reaches its axis, though the kept face is far away
status: closed
opened: 2026-12-27
priority: P2
cost: M
refs: [11758]
closed: 2027-01-02
pr: 12486
---


Found by PR 11758's review, which ran it; the lane has only read the code.
Main and that PR's head do the same. The query refuses and answers nothing
wrong.

## What

Take the outer half of a ring torus whose tube all but reaches its axis,
bored out to the middle of the tube, and ask at the ring's centre. The
centre is 0.3 to 1 m from every face of the body. `point_in_solid` settles
no ray while the tube stops short of the axis by less than about 1.7e-3 m at
ε 1e-6, or about 4e-5 m at 1e-9: the reading in band is
`LineQuadricRead::TorusDisc`, and with the tube closer still it is
`RayExhausted`.

## Why

A line through the centre passes the tube's inner side twice, or just
misses it, and its two roots there are too close to tell apart, so every ray of the schedule is set aside by
the torus arm (`carrier_roots` in `crates/topo/src/solid_contain.rs`, through
`torus_crossings`). It reads the carrier, and never asks whether the face
holds the place where the roots run together. The cone's arm had the same
fault at an apex, where the double root is now offered as a root and the
face's region drops it. The torus's door says that its count is unread and
not where, and a ray through the centre has two more roots, on the tube's
outer side, that have to be kept.

## What would close it

A stretch of the ray whose roots the door cannot count is dropped where the
face is clear of it, as `spline_crossings` drops one by `none_within`, and
the roots elsewhere are read.

## Closed 2027-01-02

A line's crossings of a torus are now read on the line's own distance to the
tube (`crates/geom-brep/src/curve_face/torus_turns.rs`): the places where it
turns, three at most, and the side of the tube at each, a decided length. No
quartic is formed.
A line through the centre comes to the tube's inner side by the gap that is left
there, and reads past the band as soon as the gap does. The centre of this row's
body reads outside from a gap of 12 ε
(`bool3_torus_doors::the_centre_of_a_nearly_closed_ring_reads_outside`, `sweep`).
