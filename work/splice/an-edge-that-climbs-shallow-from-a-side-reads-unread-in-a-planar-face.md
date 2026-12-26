---
id: an-edge-that-climbs-shallow-from-a-side-reads-unread-in-a-planar-face
kind: issue
title: An edge whose foot is on a face's side, and that leaves the plane at a slight slope, is unread and not stale
status: open
opened: 2026-12-26
priority: P3
cost: M
---

`rests_in_planar_face` (`crates/topo/src/census.rs`, PR 11174) asks where the
face's boundary cuts the edge before it asks whether the edge is on the plane at
those cuts. Where the cuts refuse in band, the pair is unread, though the edge
plainly leaves the plane. The carry refuses its operation on an unread pair
(`CarryRefused`), so each is an operation that may be lost. **None is known to
be:** no chain of the review lost one, some 7,100 operations with posts 2 to
12ε beside a side among them.

Pairs that go unread where main before PR 10816 (`e3f2b080819`) says stale, of
12,000 poses at each ε, with the answer for a stretch of no length in place:

| slope of the edge | 1e-9 | 1e-6 | 1.37e-12 |
|---|---|---|---|
| 0.2 and steeper | 0 | 0 | 0 |
| 0.1 to 0.2 | 30 | 31 | 30 |
| 0.01 to 0.1 | 318 | 332 | 325 |
| under 0.01 | 349 | 692 | 344 |

25 poses of them have the foot on a SPLINE side, with the edge along the side or
within 3 degrees of it. Probe: `rv11_far.rs` on the branch
`splice/review2-11174-extra-record-row` (`ecda3c492`), its README beside it.

**Tried, and worse:** looking for the cuts only where the edge is near the
plane. 294 unread of 5,429 at 1e-9, against 69: that part of the edge runs
beside the spline from end to end, and nothing in it is clear of the side.

**Not tried:** the ends before the cuts. An edge with one end shown off the
plane can rest only between its foot and a cut, so where no other point of the
boundary can be on the plane there may be nothing to look up.
