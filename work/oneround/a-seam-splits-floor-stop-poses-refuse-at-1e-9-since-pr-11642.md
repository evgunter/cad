---
id: a-seam-splits-floor-stop-poses-refuse-at-1e-9-since-pr-11642
kind: issue
title: The seam-split census's eight floor-stop poses refuse at 1e-9, since PR 11642
status: open
opened: 2027-01-01
priority: P2
cost: M
---


`sweep::all an_aimed_ray_from_far_reads_a_split_side_right::the_seam_split_census_reads_no_side_inside_out`
(`crates/sweep/tests/an_aimed_ray_from_far_reads_a_split_side_right.rs`, slow set)
has been red at 1e-9 since **ONEROUND PR 11642** ("no door takes twelve numbers as
a rigid motion", merge `67358acea42`). Bisected by GREEN over main's first-parent
merges from `6070ea05cac` (2026-12-26, passes) in release at 1e-9: the merge
before it (`6d6e2c69068`) passes and the merge fails. Main at `f0f95321812`'s base
reads the same.

```
assertion `left == right` failed: the poses whose measure stops at its floor
  left: []
 right: [(1, 5e-7, 0.0, 1.0), …, (1, 1e-6, 0.1, -1.0)]
```

The census pins (`FLOOR_STOPS`) the eight poses at the second azimuth, `5·10⁻⁷`
and `10⁻⁶` off tangency, whose sliver side's measure stopped at its floor short of
the pinned resolution, and says their wanted reading is `Built`
(`work/spiricarm/a-seam-split-slivers-measure-stops-at-its-floor-2600-volumes-wide-since-the-rotational-cylinder-lane.md`).
Since the PR none stops at its floor, but none builds either. The census's line
at 1e-9 reads the four at `5·10⁻⁷` as a side refused on the ellipse's own rounding
(`C`) and the four at `10⁻⁶` as the split refused (`R`):

```
SEAM-CENSUS eps=1e-9: of 384, 260 build, 24 refuse a side on the ellipse's rounding,
0 refuse a side unread, 100 refuse the split, 0 read a side inside out
```

No side reads inside out. The PR rebuilds a stated frame from its directions, so the
cylinder at that azimuth is placed by another rounding; it names no split.

GREEN (lane C, round 18) pinned the census at 1e-9 on that reading, inside lane
A's pin at the least ε.

## Done when

The eight poses build (the floor row's wanted reading), or the census asks the
refusals they give with their reason, and the pin comes off.
