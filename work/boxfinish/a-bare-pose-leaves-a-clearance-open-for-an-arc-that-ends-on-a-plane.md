---
id: a-bare-pose-leaves-a-clearance-open-for-an-arc-that-ends-on-a-plane
kind: issue
title: The bare pose of an arc whose end lies on a plane leaves its clearance open over a box, since the pose places no root
status: open
opened: 2026-12-26
priority: P2
cost: E
---


Found by the review of PR 11260 (M2), which reads an arc's own clearance off a plane ahead of the
arm (`arc_off_the_plane`, `crates/geom-brep/src/curve_face/pose.rs`).

`cross` finds the meeting at the end, and so says that no member can be clear. `pose` alone answers
`Isolated`, whose roots are not placed there, so it says nothing of the clearance, and an undecided
one stays on the record.

**Measured by the reviewer**, over `Sym`, with the start on the plane at every member and turned, or
the plane leaning about it: from a half-width of 3e-5 on, one reading is open where main before that
PR had none. At 1e-5 and below they agree.

**Who asks so**: `slit::carrier_pose` (`crates/topo/src/boolean/slit.rs`), by `holding`, of an edge
whose two ends lie on a face. The reviewer's 18 boxed Booleans of that shape closed either way, so
what it costs is a split, by what was seen.

**Cure to try**: `holding` asks whether the carrier lies on the surface, and takes every other class
for off. It could ask `cross`, where the roots are placed, or `pose` could be told that an end is on
the surface.

**Closes when** such an arc leaves nothing open at a caller in topo, with a row, or the split is shown
to be needed.
