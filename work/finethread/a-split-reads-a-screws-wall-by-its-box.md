---
id: a-split-reads-a-screws-wall-by-its-box
kind: issue
title: A split plane just past a thread's end refuses, and one square through a thread has no arm
status: dispatched
opened: 2026-12-24
priority: P1
cost: M
branch: finethread/split-asks-the-wall
---


A reviewer of PR 10374 split a rod by a plane at 1.01 of its height, 14 µm
clear of its end, and `topo::split` refused it as a plane that may meet the
wall (`SplitReduceError::CurvedBooleanUnsupported`). The boolean does not
have this: it asks `geom_brep::screw_stand::screw_stand`, which answers
`Clear` past the band, and `crates/sweep/tests/screw_walls_cut_square.rs`
holds that at 14 µm.

The split has a gate of its own
(`crates/topo/src/splitting/classify.rs`, `carrier_gate`). It reads each
wall's and each spline edge's reach along the plane's normal off its cover,
which is looser than the wall. The same looseness is read again by the
finish (`splitting::finish`, `held_in_half_space`), so asking `screw_stand`
at the gate alone may move the refusal there. That was read and not run.

A plane square through a thread refuses in a split too, for want of an arm.
Until there is one, a block subtracted from the rod cuts it at the same
plane.

## Done when

The gate and the finish ask `screw_stand` of a screw's wall, the plane 14 µm
past the end splits nothing off and says so as for any other body, and one
square through the thread either cuts or has a row of its own.
