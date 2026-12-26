---
id: a-thin-prism-through-a-pipe-refuses-its-ring-by-the-path-readers-end-readings
kind: issue
title: A thin prism standing through a pipe's wall refuses the way its ring winds: the path reader holds a corner's end readings in band
status: open
opened: 2026-12-24
priority: P3
cost: M
---


Found by `scalar/a-cylinder-loops-turn-is-read-unrolled`, 2026-12-24.

A prism on a thin triangle, 10.5 to 25ε across its base and 1e-4 to 1e-2
long, standing through the wall of a unit pipe away from its seam, cuts one
island in the wall. Of 60 such prisms at random, 31 to 33 refuse all of ∪, ∩
and both differences, at each of ε 1e-6, 1e-9 and 1e-12, with
`SelfCheck::RingWinding`: "which way a ring run of the section winds is
undecided". No movement within ε turns those islands over.

A plane's germ inside a cylinder's face rides a component of the pair's
carried section (`rides_carried` in `crates/topo/src/boolean/join.rs`), so its
island closes as `IslandClosing::Carried` and is read by
`chord_join::path_island_winding_closed_by`, and not by the reader of a
loop's turn. What refuses is a path's end near a boundary edge: in 132
readings the predicate was `EndRunRead::Off` 124 times, `EndRunRead::At` 4
and `RingPathRead::InSpan` 4. In a corner as thin as these a path's end is
within Kε of a second edge wherever it is put.

The reader of a loop's turn answers this for a cylinder's wall
(`crates/topo/src/loop_winding/wall.rs`), given the carried chord's image: a
plane section's image on the wall is a `Wave`. Whether a carried island is to
be read so, or a wall island by the path, is
`work/sect/chart-island-winding-is-a-second-reader-of-a-spline-walls-island-side.md`.
