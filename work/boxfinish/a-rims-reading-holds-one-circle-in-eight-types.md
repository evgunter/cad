---
id: a-rims-reading-holds-one-circle-in-eight-types
kind: issue
title: rim_wedge holds one circle and its cuts in eight types, and finds a face's cuts by index arithmetic
status: open
opened: 2026-12-24
priority: P4
cost: M
---

Found by PR 10838's review, by reading. `crates/topo/src/rim_wedge.rs` holds a rim, the
place it is read from, its cuts in order, a place, a stretch, a face's reach and its rides
before and after they are placed: `Rim`, `RimStart`, `CutOrder`, `Stop`, `Stretch`,
`FaceOnRim`, `Ride` and `Placed` (in `Rides`). `Rides`, `Ride` and `Placed` look mergeable:
one is the other with its cuts looked up.

The second face's cuts start past the first's in one list, and `FaceOnRim::placed` finds a
face's own by `first + cut`. A list for each face would need no such arithmetic.

No behaviour changes.
