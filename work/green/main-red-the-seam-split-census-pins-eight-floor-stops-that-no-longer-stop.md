---
id: main-red-the-seam-split-census-pins-eight-floor-stops-that-no-longer-stop
kind: issue
title: Main red: the seam-split census pins eight poses whose measure stops at its floor, and at 1e-9 none does
status: closed
opened: 2026-12-29
priority: P1
closed: 2027-01-01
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

## Closed (GREEN, lane C, PR 12400)

Bisected in release at 1e-9: it turned at **ONEROUND PR 11642** (merge
`67358acea42`, "no door takes twelve numbers as a rigid motion"); the merge before
(`6d6e2c69068`) passes. The eight poses no longer stop at the floor, but they do not
build either: the four at `5·10⁻⁷` refuse a side on the ellipse's rounding and the
four at `10⁻⁶` refuse the split. Pinned at 1e-9, inside lane A's least-ε pin, with a
P2 on ONEROUND: `work/oneround/a-seam-splits-floor-stop-poses-refuse-at-1e-9-since-pr-11642.md`.
Nothing traces to NEARPOINT.
