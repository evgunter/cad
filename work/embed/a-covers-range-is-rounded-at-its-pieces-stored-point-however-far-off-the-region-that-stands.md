---
id: a-covers-range-is-rounded-at-its-pieces-stored-point-however-far-off-the-region-that-stands
kind: issue
title: A cover's range from a point is rounded at its piece's stored point, so a slab whose axis origin stands far off it reads loose along an enclosed direction
status: open
opened: 2026-12-24
priority: P3
cost: E
---


Found by the review of PR 10538 (2026-12-24).

`Cover::support_from(p, dir)` (`crates/geom/src/cover.rs`) takes `p` off the
point each piece stores and then adds what the piece states from it: a slab's, a
wall's and a frustum's heights along the axis, a patch's and a centre-held arc's
radii. Where the stored point stands far off the region the two are large and
cancel, and the rounding is `dir`'s width times that distance. A slab one high
whose axis origin is 1e4 down its axis, along a direction 1e-6 wide, reads each
end 2.8e-2 loose, and 1.4e-6 with the end's own point formed first. No verdict is
known to rest on it.

**Forming the end's point first is not the mend alone.** For a slab that is
`(origin + axis·h - p)·dir`, which reads the height once for each coordinate. A
boxed body's window ends are enclosures, and across the axis the height drops
out only where `axis·dir` is read first: with ends 1e-3 wide each way the reach
across it went from 7e-16 to 1e-3. Each form is a bound, so the lesser of the
two is the candidate, at twice the arithmetic for each slab and frustum. A
patch and a centre-held arc have no such form: that is how they are stored
(`work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md`).

**Done when** a slab, a wall and a frustum read as tight along an enclosed
direction wherever on their axis the origin stands, with boxed ends no looser
than now, and
`geom::cover::tests::range_from_rows::a_covers_range_from_a_point_holds_it_and_is_as_tight_far_out`
holds such a one.
