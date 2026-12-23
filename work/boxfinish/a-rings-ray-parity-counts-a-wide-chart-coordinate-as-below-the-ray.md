---
id: a-rings-ray-parity-counts-a-wide-chart-coordinate-as-below-the-ray
kind: issue
title: A ring's ray parity reads a piece's end with width as NaN, which counts as below the ray, so over a box a crossing can be missed and a side read wrong
status: open
opened: 2026-12-23
priority: P1
cost: M
---

Found by the boxed loft's lane, sweeping for readers that take one number out of a wide value without saying
so. Read, not reproduced: no body is known to reach it.

`topo`'s ring placement hands `chain_parity::ray_parity_as` its pieces' extents and ends through
`value_channel()` (`pcurves_rings.rs`, `Piece::ray`, `Piece::boxed`, `Piece::ends`), which is NaN for a value with
width. The clearance is decided at `T`, but the count is not: `v0 > cv || v1 < cv || u1 < cu` and
`parity ^= (s[1] >= cv) != (e[1] >= cv)` compare `f64`s, and a NaN compares false. So an end with width, wholly above the
ray, counts as below it.

**By hand.** Outline `(0, 0), (10, 0), (10, H), (0, 5)` with `H ∈ [6, 7]`, asked about `(3, 2)`: the top edge's right half is
clear of the query and crosses nothing the count sees, so the parity is even and the point inside reads `Out`.

`Outer::from_pieces`' reach folds the same values with `f64::min` and `max`, which drop a NaN, so it is the hull of the
point-valued ends only, and `place_ring` can try too few shifts.

**Fix, not designed.** Decide each end's side of the ray at `T`, and where one is not decided read no
side.
