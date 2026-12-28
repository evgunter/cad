---
id: a-face-whose-side-lies-on-a-whole-walls-seam-refuses-as-touching
kind: issue
title: A face whose own side lies on the seam of a wall a whole period wide is read against the wall's seam sides, and the pair refuses as touching
status: closed
opened: 2026-12-27
closed: 2026-12-28
branch: charttail/a-wall-is-a-slab
pr: 11977
priority: P1
cost: M
---


Found while closing `two-faces-that-each-wrap-a-whole-period-share-their-seam-edges-and-refuse-as-touching`, on its branch `charttail/a-full-wall-is-a-band`.

## What it reaches

`as_bands` in `crates/topo/src/chart_region.rs` reads a pair as bands only where **both** faces are a whole period wide in a channel that closes. A wall a whole period wide (a ring's tube, a rod's wall) against a face that is not, whose own side lies on the wall's seam line (a pad whose side plane runs through the axis at the seam's angle), still goes to the general walk. There the pad's side is collinear with the wall's seam side on one copy, and touches the other seam side from outside on the copy a period over, so the pair refuses `TouchingBoundary`, though the wall's seam sides are no boundary on the surface and the two share an area.

Pinned at chart level in `two_walls_a_whole_period_wide_are_read_as_bands_round_an_axis` (topo, `chart_region::inf_arms`): on a cylinder of radius 2, the wall `[0, τ] × [0.2, 0.6]` against `[0, 1] × [0.3, 0.5]` refuses `TouchingBoundary`. Not run at body level: the 432-pose rows in `crates/sweep/tests/a_loop_round_its_wall_bounds_no_chart_region.rs` choose their seams off every side of a cut or a pad (`seams`), so a pad from the seam's own angle (`wedge(turn, …)` on `donut_at(turn, …)`) is the pose to try.

It is a refusal, never a wrong answer. P1 as verb breadth past the everyday shapes, as the ring in its groove was: a quadrant pad on a part whose seam is at its default angle is that pose.

## What could read it

- The wall read as the band it is against any other face: in the chart, the slab between its sides across the channel, which against one copy of the other face is the wall's rectangle widened along the channel past that copy's hull. The region walk then never meets the wall's seam sides. Rings are read by their areas, wherever drawn, so widening the outer moves nothing else. This is a reading of its own beside `band_overlap`, which needs both faces to be bands.
- The topology: an edge both of whose uses are the face is a seam (`cell_region.rs`, `region.rs`, `torus_region.rs` read it so), and the walk could leave such an edge out of the face's outline. The chart polygon then no longer closes, so this is the larger change.


The same class holds for a wall short of a period by a real gap (1e-4 m) drawn from the same seam as a whole wall and overlapping it across: it refuses `TouchingBoundary` too (found by the review of PR 11831).

## Closed

**What landed** (`crates/topo/src/chart_region.rs`): the row's first reading. In `overlap_of_uv`, for each copy the seam gate gives and only where both outers' order is shown, `walls_of` reads each face as a band round each closed channel (`wrap_band`, now returning a `Wall`: its sides across and which way its span runs). Where both are bands round one channel, `as_bands` reads them as before. Otherwise `as_slab` draws each face that is a decided wall as the slab it is against the other face's copy: its rectangle widened along that channel from half a period short of the other's hull to half a period past it, its sides across, sense and order kept, in each channel where it is one. The general walk then reads the slab, whose sides along the channel stand half a period clear of the other face, so wherever half a period at the least arm is over the band a side of that face on the wall's seam is read against nothing (`slab_or_drawn`). Where the slab reading refuses, the pair is read as drawn too, and the first answer is taken; where neither answers, the slab's refusal is the pair's, and the reading not taken is superseded. The seam fuzzer at effort 200 found such a pair on a net at `Interval` and ε 1e-12, which the walk answered as drawn and the longer slab left undecided on `ChartRegionRead::Parallel` (the precision limit filed below). The fallback also answers at `f64`, where a face's rims lie on the slab's. On one copy the two readings may differ, and either answer taken is still sound for the pair. The slab and the wall are one set over the copy's hull. An area as drawn is an overlap of the two faces' own drawings. `Empty` as drawn holds of that copy alone, and `across_copies` answers `Empty` only where every copy does. A whole wall's drawing spans a period, so a face that shares an area with it or touches it has a copy whose hull meets the drawing; `copies_near` lists that copy, and its reading as drawn is not `Empty`. A span the turn rule leaves undecided is no wall, and the walk reads the pair as drawn, as before; its escalation is superseded.

**Why widening moves nothing else.** Checked in the code: `ScaledFace::build` keeps a ring only as `(|2A|, P)`, and `less_rings` and `band_overlap` read rings by those measures alone, so a ring is deducted wherever it is drawn. The slab's arms are those of the pair's window: an arm along a channel varies only across the other, and widening along `v` happens only for a wall a whole period of `v`, which the window already holds. The other face fits a period (the seam gate), so in the window of its hull the slab and the wall share with it the same set on the surface.

**Pins.**

- `chart_region::inf_arms::two_walls_a_whole_period_wide_are_read_as_bands_round_an_axis`: the wall `[0, τ] × [0.2, 0.6]` against `[0, 1] × [0.3, 0.5]` on the cylinder of radius 2 answers `PositiveArea` (was `TouchingBoundary`, *Not yet*). The "hair short" row of `walls_read_as_bands` (a wall short of a period by 4e-9 m at the greatest arm, against a whole wall) now answers `PositiveArea` both orders on every kind: the whole wall is read as its slab, and the two do share an area.
- `chart_region::inf_arms::a_face_on_a_walls_seam_is_read_against_the_wall_as_a_slab` (fast: cylinder, and a torus's tube channel, ε default) and `..._at_every_eps` (slow set: cylinder, cone, sphere zone, torus both channels, nets closed in `u`, in `v` and both ways, at ε default, 1e-6 and 1e-12): faces drawn from the seam, to it, astride it and a period on, and **the review's case**, a wall short of a period by a real gap of 1e-4 m drawn from the same seam as a whole wall, read against the wall: `PositiveArea` where they overlap across, `TouchingBoundary` at either rim, `Empty` apart; both orders, at `f64` and `Interval`. The review's case now answers, and rightly: the short wall overlaps the whole one across, so they share an area, and at a rim they touch. Two pads each side of the seam (no bands) still refuse `TouchingBoundary`. At `Interval` a rim touch may escalate instead, and on a net past ε default any row may refuse (`a-pair-off-a-nets-first-period-escalates-parallel-at-an-enclosure-at-a-tight-eps`, filed): a refusal, never a wrong answer.
- `chart_region::inf_arms::a_wall_drawn_from_any_corner_either_way_is_read_as_its_slab`: the wall drawn from each of its four corners, along its sense and against it, round a cylinder's axis and a torus's tube, against pads from the seam and astride it. Red where the slab ignores which way the wall's span runs, or where its corners ignore the first row.
- `slab_or_drawn`'s fallback: `chart_region::inf_arms::a_pair_the_slab_leaves_undecided_is_read_as_drawn` (at `f64`, a face short of a period by 1.5ε with a whole wall's rims, against the whole wall, on a cone, a torus and a net closed both ways) and `chart_region::seam_fuzz::a_pair_whose_slab_escalates_on_a_net_is_read_as_drawn` (the fuzzer's pair, written down). Both red where only the slab's answer is taken.
- `crates/sweep/tests/a_loop_round_its_wall_bounds_no_chart_region.rs`: `a_quadrant_pad_from_a_donuts_seam_shares_an_area_with_its_tube` (fast): a donut with both seams at their default angles and the quadrant pad from its seam about the axis, less the donut: the tube against the pad's hollow answers `PositiveArea` (it refused `TouchingBoundary` with the slab switched off). `every_pose_of_a_quadrant_pad_from_a_donuts_seam_answers_right` (slow set): the seam about the axis at twelve angles, the tube's at three, the quadrants from that seam and to it: all 72 answer `PositiveArea`.
- `chart_region/seam_fuzz.rs`: one rectangle in five in a closed channel is now narrower and drawn from a whole period or to one, beside the one in five that is a whole wall, so whole-wall-against-pad pairs share a seam side; the tally counts those readings and how many answer. Three runs at effort 200 (seeds `0x11977a` to `0x11977c`), all eight walls, both scalars, three ε: zero wrong, and every pair across a seam that answers right as drawn answers here. Of the wall-and-face-on-its-seam readings, 65 to 100 % answer per wall and run, the least on the ball. The rest refuse a real touch at a rim, an unbounded arm or an escalation on a net.

**Sweep** (the shape: a reader that takes a whole-period wall's sides along its channel as boundary against a face that is no band). `chart_region`'s general walk, the one hit, mended here for a decided wall against any face; the cylinder arm reaches it through its fold. `outline_apart::interiors` has no caller but `chart_region`. Searched a second way for readers naming a whole or full period in `crates/topo/src` (`one_region`, `injective`, `split`, `containment`, `merge_faces`, `pcurves`, `spline_trim` and others): their hits read edges, cells or one loop, not two faces' outlines against each other; `cell_region.rs`, `region.rs`, `torus_region.rs` read a seam edge as no boundary, as the previous row's sweep found.

**Filed.** `a-pair-off-a-nets-first-period-escalates-parallel-at-an-enclosure-at-a-tight-eps` (P3).

