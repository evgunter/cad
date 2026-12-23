---
id: kernel-refusals-number-stations-loops-and-corners-from-zero
kind: issue
title: a kernel refusal numbers path stations, loops, segments and corners from 0, which nobody reading it can count
status: open
opened: 2026-12-22
---


## Finding

A loft refusal numbers its **sections** from 1, by
`geom_core::ordinal`, the numbering the pane's reads row uses. The
other positions a kernel refusal prints are its own indices, from 0:

- a path sweep's stations: `SkinError::PathTangentVanishes`,
  `PathStationsCoincide`, `PathFoldsBack`, `PathRollAlongTangent`,
  `PathUndecided` and `StationNotFinite` in `crates/sweep/src/skin.rs`
  ("the path's stations 0 and 1 coincide");
- a loft's loops, segments, corners and joints: `LoftError`'s arms in
  `crates/sweep/src/loft.rs` ("corner 0 of loop 0").

Loops are not a plain slip: the profile pane numbers a loop and its
steps from 0 as well (`crates/editor-core/src/node.rs`, "loop 0 step
2"), so changing the kernel's text alone would make the two disagree.
A station and a corner are different: a person wrote neither number,
and no pane shows one.

Found by reading, in the sweep of `ux/loft-refusal`; nothing was driven.

## Done when

Each of these names a thing the person can find: the path's step for a
station, the profile's loop and vertex for a corner. Loops and steps
change in the pane and the kernel together, or in neither.
