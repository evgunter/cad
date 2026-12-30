---
id: a-divided-rings-undecided-side-is-picked-at-interval-since-pr-12090
kind: issue
title: A split at Interval picks the side of a divided ring that its row reads as undecided, since PR 12090
status: open
opened: 2026-12-30
priority: P1
cost: M
---


## What

`topo::all a_band_cut_at_its_hole_alone::an_undecided_side_of_a_divided_ring_escalates_at_interval`
(`crates/topo/tests/a_band_cut_at_its_hole_alone.rs`) splits the pocketed drum level
at `Interval`. With the pocket at `+x` the section's far point stands over the
middle of the rim's one edge, half a turn from its vertex, so the row reads no
path's turn as decided and expects the join to escalate on `RingPathRead::Turn`.
Since this program's PR 12090 ("A ball cut by a plane keeps the holes on its side",
merge `ca3d8ac1ac5`) the split returns `Ok`:

> normal +1: the side is undecided, and one was picked

at ε 1e-6, 1e-9 and 1.37e-12. Green at `501780ea9b9` just before the merge, red at
it, bisected locally by GREEN lane A over main's merges from the 12-28 nightly
`2d867c8eb8d`; still red so on main `f398916ed7e`.

## Why P1

Not judged. PR 12090 has the ring join ask the faces first (`chord_join.rs`), which
may decide the side by another reading than the path's turn; if so, the row's
question has moved and the `Ok` is right. If not, the join now picks a side it
cannot decide, which could put material on the wrong side of a cut. Which of the two
it is was not read, so the row is P1 until someone does.

Pinned at every ε at main's reading (the rest of the row, the `+y` pocket, still
runs first), from
`work/green/main-red-fifty-six-new-nightly-rows-and-the-teapot-at-ea04d42367.md`.

## What would close it

Read how the split at `Interval` decides the `+x` pocket's side now. If a face
reading decides it, re-state the row on that reading and check both halves'
volumes against the closed form; if nothing decides it, the join escalates again.
A fix takes the pin out.
