---
id: two-faces-that-each-wrap-a-whole-period-share-their-seam-edges-and-refuse-as-touching
kind: issue
title: Two faces that each wrap a whole period of a channel share their seam edges in the chart, and the walk refuses them as touching: a ring in its groove answers in none of 432 poses
status: open
opened: 2026-12-27
priority: P1
cost: M
---


Found by `a-pair-across-a-seam-or-on-a-wall-with-none-is-unread-by-the-chart-region`'s pins, on its branch `charttail/a-copy-a-period-over`.

## What it reaches

A ring torus at rest in its groove: `donut_at` in `crates/sweep/tests/a_loop_round_its_wall_bounds_no_chart_region.rs`, a full circle revolved full turn with its tube one face, and a groove cut from a block by it (`groove`). Over 432 poses (both seams at twelve angles each, grooves to three depths), the tube against each groove wall refuses `TouchingBoundary` in every pose (`every_pose_of_a_ring_in_its_groove_answers_right`, which is in the slow set). Before the copies reading the pairs refused `SeamBranch`; they now pass the seam gate and stop at the outlines.

## Why

The tube's outer is the rectangle of its seams, one period in each channel, from `u₀` to `u₀ + τ`. Each groove wall runs the whole way round the axis, so the boolean gives it edges on the axis seam too, and its outer has sides on the lines `u = u₀` and `u = u₀ + τ`. Every copy of it a whole period over has its sides on those lines again. So in the chart the two outers share runs along the seam lines, and the outlines read that as a touch (`outline_apart::interiors`), after which `shared_area` asks nothing else. On the surface those sides are one seam of a face that wraps the whole turn, and not a boundary at all.

In the pose of `a_ring_in_its_groove_shares_an_area_with_each_wall` the tube is drawn `[0, τ] × [2 − τ, 2]` and the groove wall's copy one tube period back `[0, τ] × [−3.55, 0.41]`: inside the tube's rectangle, sharing its two sides at `u = 0` and `u = τ`.

## What could read it

- A face whose outer is exactly a period wide in a channel (the seam gate's "full wall", decided zero) has its two sides on that channel's seam glued. A reading that takes such a face as a band round the channel, as the cylinder arm's full-wrap fast path does for a rectangle (`wrap_band`, `band_overlap`), does not meet the seam lines.
- The interior witness certifies an area by one point inside both faces, and would answer this pair, but it is built for planes only (`InsideBoth::of`), since `contfp` needs the point on the face's plane.
