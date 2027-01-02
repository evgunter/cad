---
id: a-split-reads-a-screws-wall-by-its-box
kind: issue
title: A split plane just past a thread's end refuses, and one square through a thread has no arm
status: closed
closed: 2027-01-02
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

## Closed

The gate and the finish ask the wall (`splitting::classify::off_a_screw`), and a
plane past a thread's end, by 14 µm, a hair past the band or flush with it,
leaves the whole on one side (`crates/sweep/tests/a_split_beside_a_threads_end.rs`).

The refusal came at a tolerance of 1e-6 alone, and not from a loose cover: the
cover is exact at a square end, and the gate took 12 ε off every gap for a kind
whose error is not derived, and asked 10 ε more of the band. At 1e-9 the plane
14 µm off passed. One square through the thread is
`a-plane-square-through-a-thread-has-no-arm-in-a-split`.
