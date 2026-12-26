---
id: a-level-conics-lowest-point-asks-which-of-its-points-over-a-box-that-cannot-say
kind: issue
title: A level conic's lowest point asks for its crest, which a box of rounding about no swing leaves undecided at every split
status: open
opened: 2026-12-26
priority: P3
cost: C
---

`topo::cover::conic_trough` (`crates/topo/src/cover.rs`), read by
`census/stands_on.rs`, takes the point of a whole conic least along `up` as
the one at its height's crest (`geom::ConicPoly::crest`), "where its height
has no swing, any of its points". Over a box whose swing is rounding about
zero, the crest's direction reaches zero length. Its reading then leaves
`geom::ConicRead::HarmonicCrest` undecided, and a smaller box still holds the
rounding, so no split decides it. Any point would have done.

**By reading, not measured.** Found by the sweep of
`an-azimuth-over-a-box-that-reaches-zero-length-reads-angle-zero-and-says-nothing`.
Before that row's change such a leaf took the angle `0`, stated nothing, and
parted from a witness that had stated the row, so it certified no more then.

**Cure to weigh**: a level conic, decided so by the caller, takes a point of
its own choosing and asks for no crest.
