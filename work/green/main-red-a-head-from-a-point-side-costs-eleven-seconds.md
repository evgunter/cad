---
id: main-red-a-head-from-a-point-side-costs-eleven-seconds
kind: issue
title: Main red: a head from a point side costs 11 s in the fast set
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P0
cost: E
---

`topo clearance::part_distance::path_rows::a_head_from_a_point_side_ends_at_its_leave_beside_any_cell`
(`crates/topo/src/clearance/path_rows.rs:461`) costs 11.6 s alone on a runner
at 1.105 times the median one, 10.5 s at the median, and 18.3 s in the parallel
pass. The bar for any fast test is 1 s, so `test (kernel)` is red on every PR
that runs with it, after all its tests pass. Seen on PR 10383 (job
159449321477), which doesn't touch the file.

It came with PR 10484, merged 2026-12-24 12:46Z with its own run cancelled.
Beside it, `a_head_from_a_side_that_is_a_point_ends_at_its_leave` (`:409`)
costs 0.29 s, which is over the 0.25 s bar of a test in an edited file only.

The same merge turned two gates of `lint` red, `breakpoints-by-hand` and
`knots-f64-interim`, both at `sectors` in
`crates/topo/src/clearance/part_distance.rs`. That was reported on PR 10484 by
LATHE's orchestrator.

The row reads two fans, five rays each, to both sides, at two or three tilts:
fewer of them in the fast set and the whole table on the slow list would do.
Which of them guards what is EMBED's to say.

## Closed (2026-12-24): the rows are on the slow list

The 12 s row was put on the slow list on main. The two beside it that are over
the 0.25 s bar of an edited file, `a_head_from_a_side_that_is_a_point_ends_at_its_leave`
(0.34 s) and `rows::a_station_past_the_band_is_not_asked_for` (0.29 s), are on it
now too. PR 10646 mended the two `lint` gates.
