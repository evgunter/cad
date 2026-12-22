---
id: a-pose-presenting-half-its-cell-reddens-no-crossing-row
kind: issue
title: A pose that presents half its cell's azimuth reddens no crossing row: no row guards present_posed's cell coverage along the pose's azimuth
status: open
opened: 2026-12-03
priority: P2
cost: M
refs: [8108]
---


## Finding

From the review of PR 8108 (`embedchart/sphere-split-cost`). `present_posed` (`crates/topo/src/injective.rs`) reads a face in a pose over the rectangle `posed_cell` places the cell in. Its soundness rests on that rectangle holding every point of the face in the cell. The review mutated the rectangle handed to `present_chart_in` to half its azimuth, keeping only the upper half (M4L) or only the lower half (M4U), on `origin/embedchart/sphere-split-cost-review` (`fb018929a`, env switches `REVIEW_M4L`, `REVIEW_M4U`). No crossing row goes red. The only red is a liveness row: `self_intersection_proves_injectivity::a_two_arc_lunes_hollow_holds_at_both_scalars_in_every_placement` refuses `Departure` at `Interval`, a hundred units out.

`posed_rows::a_cone_crossing_a_posed_sphere_face_past_its_circle_is_not_certified` and its sibling `a_sphere_face_beside_a_circle_its_row_reads_by_enclosure_is_read_in_its_pose` cannot catch it. The cone strip meets the sphere along `x = B`, a parallel of the pose about `x`. So in the pose the crossing spans the rectangle's whole azimuth range, and each half still holds crossing points, which the pair is not parted across. The latitude half is caught (`posed_cell`'s latitude from the middle of `Z/r` reddens `a_poses_hull_holds_a_rows_last_piece`); the azimuth is not.

The review's own probe (`review_probes::posed_cell_holds_every_sampled_point_across_seams_and_poles`, same branch) finds `posed_cell`'s rectangle holding every sampled point, across seams and poles, on four axes at three cell sizes. So this is a missing guard, not a known defect. The arm predates PR 8108 (PR 7113).

## What a fix needs

A crossing row whose crossing lies in one azimuth half of the pose's rectangle, so that each half-mutant certifies it. That takes a partner which shares a cell with the sphere face beside its posed circle, and meets the face along a pose meridian, or at a point off the circle, rather than along a parallel. No surface of revolution about the pose's axis does that: a plane, cylinder or cone through the circle meets the sphere in parallels. A tilted plane through a vertex of the face, crossing it along a great circle through the pose's axis, is one candidate. Red under each of M4L and M4U.

## Re-measured 2026-12-17 on `bf4bee2c0d` (`embedchart/p2-triage`)

Shape only, not re-measured: a missing guard. Its witness is a mutant on a review branch, not a failing case on main, so it was not re-run.
