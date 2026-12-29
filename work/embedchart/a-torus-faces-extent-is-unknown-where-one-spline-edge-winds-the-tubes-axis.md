---
id: a-torus-faces-extent-is-unknown-where-one-spline-edge-winds-the-tubes-axis
kind: issue
title: A torus face whose section edge is one closed spline round the axis has no known extent, so a parallel it shares with the next face is placed by nothing
status: closed
opened: 2026-12-23
priority: P1
closed: 2026-12-24
pr: 10438
branch: embedgate/edge-on-its-surfaces
---


## Finding

From `embedgate/edge-on-its-surfaces` (2026-12-23, f64, ε 1e-9, depth 40,
65,536 pairs), on main `96df2b587a` with PRs 9967, 10029, 10091 and 10100.
The general pose's last body, the donut less the half-space whose plane stands
3 degrees off square to the axis through `(0, 0.2, 0)`
(`germ_plane_torus_frame::a_general_pose_builds_to_its_volume`), refuses
`Uncertified { 2v3, 5v1, Edge 3v1, Departure }` after about 1,500 splits.

The pair is **two torus faces**, not a torus and the plane: the donut's inner
and outer face, either side of the parallel along the bottom of the tube, a
closed circle. Both are `Structural` on that shared edge, in every cell logged
beside it.

## The cause

Logged at `present_chart_in`'s `Unplaced::NoSheet` exit
(`crates/topo/src/injective.rs`): the parallel is a line held on `v`, both
faces' `Boundary::extent` is `None`, and so neither axis has a sheet.

`extent_of` (`crates/topo/src/clearance.rs`) leaves the extent out where one
row that is no coordinate line may wind (`may_wind`): its box spans a whole
turn of a periodic axis. That is read off the code; which row trips it was not
logged. The plane nearly square to the axis cuts the donut in loops that go
once round it, each one closed spline edge, so its row does span a turn of `u`.
The hull on `v` is sound all the same, and it is `v` the parallel needs.

Not the seamless band's row
(`a-seamless-torus-bands-periodic-extent-is-not-read-so-a-cell-past-its-rim-is-read-by-the-raw-cell`):
there the extent is known and free on `v`; here it is not known at all.

**Confirmed** (the torus-meridian lane, 2026-12-23): with the `may_wind` guard
deleted, this pair, asked alone, goes from `Departure` to `Embedded` on both
sides of the cut.

## What to build

`embedgate/torus-extent` deletes the guard, with its argument. Whichever of that
branch and `embedgate/edge-on-its-surfaces` lands second closes this row, once
the whole body has been asked: its torus and plane pairs were not asked with the
guard gone.

## Closed

2026-12-24, with PR 10438, which lands after PR 10208. PR 10208 took the
guard out. The whole body, its torus and plane pairs included, is then
`Embedded` in 1,205 splits, and in 1,309 without the fact that an edge lies on
the other face's surface. Before PR 10208 was merged in, PR 10438 alone
refused it at the same edge as above, after 1,487.
