---
id: one-edge-at-interval-walks-two-splines-that-part-mid-way-for-seconds
kind: issue
title: At Interval, a corner whose two spline copies end together and part between them takes seconds to answer
status: open
opened: 2026-12-29
priority: P3
cost: M
---


From the lane of PR 12141, 2026-12-29. `within_curve_signs`
(`crates/topo/src/boolean/sectors.rs`) takes about 2.3 s, unoptimised, at one
corner whose two spline copies end together and part by 20 to 30 zeros
between; the other poses take 1 to 14 ms. `one_edge` tells most pairs apart by
their far ends, and these two it cannot, so it most likely pays for the whole
walk. That is inferred, and not traced.
`one_edge_rows::a_box_whose_copies_part_between_their_ends_is_told_nothing`
(slow set) holds the answer and not the time. A body with many arc corners was
timed and showed no cost; one with many spline corners was not.

**What would close it**: a pair that parts far past the band somewhere between
its ends is told apart by a few points before the walk is asked, and a body
with many such corners is timed.
