---
id: a-face-that-touches-both-ends-of-its-lap-is-split-to-the-floor-and-refused
kind: issue
title: A face that touches both ends of its lap of a closed spline wall is split to the floor and refused
status: open
opened: 2026-12-28
priority: P2
cost: M
---

## Finding

`topo::clearance::embedded` refuses a valid solid with a face on a closed spline
wall whose loop reaches both ends of a lap and is not the whole patch,
`Budget { stop: Depth }`. The third review of PR 10576 found it, told as a false
`Crosses` then; the refusal is what that PR leaves.

The solids are `topo::test_support::barrel_solid_cut_along`: a straight wall cut
into two faces by two lines of its chart, `(u, z)` from `z = 0` to `z = 1`. Tier
3 passes them all. At `f64`, ε 1e-9, each face alone, the same in `u` and `v`:

| the two cuts | the face between them | the other |
|---|---|---|
| `(0, 0) → (0.5, 1)` and `(0.5, 0) → (1, 1)` | refused | refused |
| `(0, 0) → (0.3, 1)` and `(0.7, 0) → (1, 1)` | refused | `Embedded` |
| `(0, 0) → (0, 0.4) → (0.3, 1)` and `(0.5, 0) → (1, 0.6) → (1, 1)` | refused | `Embedded` |
| `(0.3, 0) → (0, 0.35) → (0.3, 1)` and `(0.7, 0) → (1, 0.65) → (0.7, 1)` | refused | `Embedded` |
| `(0.05, 0) → (0.3, 1)` and `(0.7, 0) → (0.95, 1)` | `Embedded` | `Embedded` |

At ε 1e-6 the first cut's face is refused as a `Sliver` at `SelfGap` instead.

The row is `a_face_that_reaches_both_ends_of_its_lap_is_no_crossing`
(`crates/topo/tests/a_face_across_its_walls_seam_is_embedded.rs`).

## Reading, not traced

The face touches the end `u = 0` at a vertex, say, and the end `u = 1` at
another height. The window is the whole lap, so it holds that vertex at `(0, 0)`
and its other name `(1, 0)`. The face is not at `(1, 0)` in this lap. But the
reader of a cell's region takes a place by every copy a lap apart
(`Trim::place`, `crates/topo/src/spline_trim.rs`), as it must for a face stored
in another lap than it is asked in, and says `Undecided` of any cell that holds
the other name. That cell and the one at `(0, 0)` are at no distance and share
nothing, so the pair is split to the floor.

## Fix

The window's boundary is lifted, and in the lap the window is
(`window_once`, `crates/topo/src/clearance.rs`). Read a cell of such a window in
the cover, against that boundary and with no copies: the other name is then off
the face, `Outside`, and its pairs are gone. `Trim::place_in_cover` reads a
point so today.

## Done when

Every face of the table is `Embedded`.
