---
id: two-faces-that-each-wrap-a-whole-period-share-their-seam-edges-and-refuse-as-touching
kind: issue
title: Two faces that each wrap a whole period of a channel share their seam edges in the chart, and the walk refuses them as touching: a ring in its groove answers in none of 432 poses
status: closed
opened: 2026-12-27
closed: 2026-12-27
branch: charttail/a-full-wall-is-a-band
pr: 11831
priority: P1
cost: M
---


Found by `a-pair-across-a-seam-or-on-a-wall-with-none-is-unread-by-the-chart-region`'s pins, on its branch `charttail/a-copy-a-period-over`.

## What it reaches

A ring torus at rest in its groove: `donut_at` in `crates/sweep/tests/a_loop_round_its_wall_bounds_no_chart_region.rs`, a full circle revolved full turn with its tube one face, and a groove cut from a block by it (`groove`). Over 432 poses (both seams at twelve angles each, grooves to three depths), the tube against each groove wall refuses `TouchingBoundary` in every pose (`every_pose_of_a_ring_in_its_groove_answers_right`, which is in the slow set). Before the copies reading the pairs refused `SeamBranch`; they now pass the seam gate and stop at the outlines.

## Why

The tube's outer is the rectangle of its seams, one period in each channel, from `u₀` to `u₀ + τ`. Each groove wall runs the whole way round the axis, so the boolean gives it edges on the axis seam too, and its outer has sides on the lines `u = u₀` and `u = u₀ + τ`. Every copy of it a whole period over has its sides on those lines again. So in the chart the two outers share runs along the seam lines, and the outlines read that as a touch (`outline_apart::interiors`), after which `shared_area` asks nothing else. On the surface those sides are one seam of a face that wraps the whole turn, and not a boundary at all.

In the pose of `a_ring_in_its_groove_passes_the_seam_gate` the tube is drawn `[0, τ] × [2 − τ, 2]` and the groove wall's copy one tube period back `[0, τ] × [−3.55, 0.41]`: inside the tube's rectangle, sharing its two sides at `u = 0` and `u = τ`.

## What could read it

- A face whose outer is exactly a period wide in a channel (the seam gate's "full wall", decided zero) has its two sides on that channel's seam glued. A reading that takes such a face as a band round the channel, as the cylinder arm's full-wrap fast path does for a rectangle (`wrap_band`, `band_overlap`), does not meet the seam lines.
- The interior witness certifies an area by one point inside both faces, and would answer this pair, but it is built for planes only (`InsideBoth::of`), since `contfp` needs the point on the face's plane.

## Closed

**What landed** (`crates/topo/src/chart_region.rs`). The cylinder arm's full-wrap path is the reading for every closed channel. `wrap_band` reads a rectangle's span along either channel (a row's along `u`, a column's along `v`) against that channel's period, forward at the least arm and a whole period at the greatest (`whole_wall`, the turn rule's `Whole`: the excess under the band at the greatest arm over the pair's window, so under it everywhere). `band_overlap` reads two bands across the channel: the overlap of their sides' interval, decided apart, touching or overlapping, then the band's mean width, metred by the copy's least arms as `ScaledFace` meters, rings deducted as before. `overlap_of_uv` asks `as_bands` of each copy the seam gate gives, after both `ScaledFace`s are built (so a loop against its sense still refuses as it did) and only where both outers' order is shown: in the first closed channel where both faces are bands, the pair is read so; otherwise the general walk reads it, as before. A span the turn rule leaves undecided is the walk's, and that escalation is superseded. The cylinder arm's own fast path calls the same two functions, with the same arithmetic as before.

**Glued or not.** Whether a band's sides along the channel are one seam edge used twice was not read, because no answer depends on it: a band's sides lie between its sides across, so two bands apart across the channel have their sides apart too; and a face cut along that line differs from the band by a line, which holds no area and leaves the closure and every overlap with another face's interior unchanged. `band_overlap`'s doc says so.

**Pins.**

- `crates/sweep/tests/a_loop_round_its_wall_bounds_no_chart_region.rs`: `a_ring_in_its_groove_shares_an_area_with_it` (renamed from `a_ring_in_its_groove_passes_the_seam_gate`) answers `PositiveArea`; `every_pose_of_a_ring_in_its_groove_answers_right` (slow set) now asserts all 432 pairs answer, against the oracle that each shares an area: 432 of 432 answer, all right, at ε default, 1e-6 and 1e-12. `every_pose_of_a_pad_on_a_cut_donut_answers_right` is unchanged (270 answer, all right).
- `chart_region::inf_arms::two_walls_a_whole_period_wide_are_read_as_bands_*` (topo; four tests): on a cylinder, a cone, a sphere, a torus in either channel and spline nets closed one way and both ways, two walls drawn from one seam (sharing their seam sides) and from seams a third of a period apart read `PositiveArea`, `TouchingBoundary` at a rim touch, and `Empty` apart, both orders, at `f64` and (the shared seam) `Interval`. A wall short of a period by a span in the band goes to the general walk, whose escalation is the pair's, not the band's. The whole torus tube against a wall round its axis answers.
- `chart_region/seam_fuzz.rs`: one rectangle in four in a closed channel is a whole wall, half of those drawn from a whole period, so wall pairs share seam sides. Zero wrong at effort 200 on all eight walls, at both scalars and three ε; of the readings of two whole walls (636 to 1,608 per wall), 85 to 100% answer, the rest refusing a touch across the channel or a window to a pole.
- `chart_region` (143 tests) at ε default, 1e-6 and 1e-12; the cylinder rows `mate5_wrap_band_*`, `mate5_band_overlap_*` and `turn_rows`' agreement rows go through the new signatures.

**Sweep** (the shape: a reader that takes a face's sides along a closed channel as its boundary where the face wraps the whole period). `chart_region`'s general walk, the one hit: mended for two rectangles that are both bands. `cell_region.rs`, `region.rs`, `torus_region.rs` and `ruled_region.rs` already read an edge both of whose uses are the face as no boundary; `spline_trim.rs` reads a closed channel's seam as an edge of nothing. `containment.rs` and `contfp` are planar. `outline_apart::interiors` has no caller but `chart_region`. What the search could not match: a reader that never builds a polygon of the face; searched a second way for comments saying a seam is no boundary in `topo` and `geom-brep`, which found the four region readers above.

**Filed.** `a-face-whose-side-lies-on-a-whole-walls-seam-refuses-as-touching` (P1): a wall against a face that is not a band, whose own side lies on the wall's seam line, still refuses `TouchingBoundary`; pinned at chart level.

