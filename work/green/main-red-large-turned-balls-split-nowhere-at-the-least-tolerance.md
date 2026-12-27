---
id: main-red-large-turned-balls-split-nowhere-at-the-least-tolerance
kind: issue
title: main red: no large turned ball splits at the least tolerance, and the row asks that one does
status: open
opened: 2026-12-27
---

Filed by NEWVERBS. `sweep::all`
`self_intersection_proves_injectivity::large_turned_balls_are_read_at_their_own_radius`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs:777`) fails at
`CAD_TOLERANCE_EPS=1.37e-12`, the least tolerance: "0 splits". It fails so on
main with PR 11899 in it (2026-12-27) and on PR 10225's branch alike.

All three balls still hold, so nothing is misread. The row asks that at least
one of three balls splits a pair, and which does is the rounding of its rows, as
the row's own words say. So either that rounding moved with a merge, or the
reading takes a wider concession than it did, which is what the row is there to
catch. Which of the two was not looked at.
