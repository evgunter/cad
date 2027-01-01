---
id: main-red-the-seam-split-census-pins-eight-floor-stops-that-no-longer-stop
kind: issue
title: Main red: the seam-split census pins eight poses whose measure stops at its floor, and at 1e-9 none does
status: closed
opened: 2026-12-29
closed: 2027-01-01
pr: 11642
priority: P1
---

`an_aimed_ray_from_far_reads_a_split_side_right::the_seam_split_census_reads_no_side_inside_out`
(`crates/sweep/tests/an_aimed_ray_from_far_reads_a_split_side_right.rs:331`), a slow
row, on main at ab736d73a7e, at ε 1e-9:

```
assertion `left == right` failed: the poses whose measure stops at its floor
  left: []
 right: [(1, 5e-7, 0.0, 1.0), (1, 5e-7, 0.0, -1.0), (1, 5e-7, 0.1, 1.0), (1, 5e-7, 0.1, -1.0),
         (1, 1e-6, 0.0, 1.0), (1, 1e-6, 0.0, -1.0), (1, 1e-6, 0.1, 1.0), (1, 1e-6, 0.1, -1.0)]
```

The eight are the poses that `FLOOR_STOPS` pins, at the second azimuth. The row says
that the wanted reading of each is `Built`, so the pin may only have to go; what the
poses read now was not printed. What changed it was not looked for. At 1e-6 the row
passes, and at 1.37e-12 it stops earlier
(`main-red-two-seam-split-rows-refuse-a-side-on-the-ellipses-rounding-at-the-least-eps`).

## Settled (2027-01-01, GREEN lane A)

No pose of `an_aimed_ray_from_far_reads_a_split_side_right::the_seam_split_census_reads_no_side_inside_out`
stops its measure at its floor now, at any ε row. GREEN lane C bisected the change, in
release at ε 1e-9, to ONEROUND's PR 11642 (merge `67358acea42`, "no door takes twelve
numbers as a rigid motion"); its parent still stops the eight poses. So `FLOOR_STOPS` is
empty, and the census asks that no pose stop at its floor. On main the census passes at
1e-9 and 1e-6 and under its least-ε pin, and the hair-off row passes at every ε.

