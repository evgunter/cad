---
id: a-long-threads-chords-are-placed-among-its-rows-by-a-general-reader
kind: issue
title: At a tight tolerance a long thread's cut takes half an hour, placing each chord among the wall's rows and columns
status: dispatched
opened: 2026-12-26
priority: P1
cost: M
branch: finethread/long-thread-cuts
---


At ε = 1.37e-12 a shank of radius 2.759 mm run through 20 turns of M6 is
joined to the right volume in 1733 s, beside other work, where ε = 1e-9 takes
seconds. Sampled, nearly all of it is `ChordJoiner::rehome_rings`
(`crates/topo/src/chord_join.rs`): for every chord minted, `path_ring_side`
projects points to the whole wall (`SplineWall::paths`) and meets the wall's
rows and columns with the chords by the general curve-pair reader
(`ring_path`'s `spline_crossings`).

Both are lines of one chart there, a row and a column, so where they cross is
known from their two chart values, and which side a ring is on from the order
of its rows.

The tests of `crates/sweep/tests/screw_walls_turned_and_bored.rs` that take 20
turns take fewer at such a tolerance because of this.

## Done when

Those tests take 20 turns at every tolerance within the nightly's limit.
