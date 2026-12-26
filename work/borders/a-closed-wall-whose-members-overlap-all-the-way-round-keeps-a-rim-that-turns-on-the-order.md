---
id: a-closed-wall-whose-members-overlap-all-the-way-round-keeps-a-rim-that-turns-on-the-order
kind: issue
title: A closed wall whose members overlap all the way round keeps two faces, and which rim is between them turns on the member order
status: open
opened: 2026-12-26
priority: P1
cost: M
---

## Witness

Two sectors of one cylinder of radius 1 and height 2, turned about its axis: A
from 0 to 200 degrees and B from 180 to 380. As a union they are the whole
cylinder, 4 faces in both orders, two of them its wall. Listed A, B the wall is
parted at 0 and 200; listed B, A at 180 and 20. So the names differ, on main
`de775e13e` too. A bore and a cone do the same, and so do three and four sectors
that overlap in a chain all the way round, or two with a third over one of
their joints.
The counts agree in every order since PR 11252, and nothing refuses.

## Why

Member walls that overlap are one face, and the step glues them
(`crates/topo/README.md`, `[topo.seams]`). Here that face would close on
itself, and no edge that an author wrote is left to keep its period open. The
merge refuses the glue that closes it (`Body::adopt_most` in
`crates/topo/src/merge_faces.rs`), so two pieces stay. The place where one's
copy ends is where the first listed member's wall does.

## Done when

The wall is one face with one seam at a place that the wall alone fixes, or two
at places that it fixes, and the names are the same in every order. An edge
with one face on both its sides rests only as a wrap edge today
(`describe_edges` in `crates/topo/src/boolean/ops.rs`), so a rim that becomes the seam would have to be
restated as one.
