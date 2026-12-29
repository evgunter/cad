---
id: a-face-with-a-hole-is-read-by-the-holes-area-alone-and-refuses-a-pad-in-or-beside-it
kind: issue
title: The chart region reads a face's ring by its area alone, so a pad inside the hole, or on the face beside a large one, refuses
status: open
opened: 2026-12-27
priority: P2
cost: M
---


Found by `a-pair-across-a-seam-or-on-a-wall-with-none-is-unread-by-the-chart-region`'s pins, on its branch `charttail/a-copy-a-period-over`.

## What it reaches

A donut with its top cut away over half its turn, above `z = 0.4` (`cut_over_half` in `crates/sweep/tests/a_loop_round_its_wall_bounds_no_chart_region.rs`), against three pads, each a wedge about the axis less the donut (`pads`): one on the tube clear of the cut, one astride the cut's side, one inside the cut clear of its floor and sides. Over 432 poses (both seams at twelve angles each, the three pads), 270 answer, all right, and 162 refuse `Escalated` on `ChartRegionRead::Area` (`every_pose_of_a_pad_on_a_cut_donut_answers_right`, in the slow set). The 162 are 54 poses of each pad, and they are the poses where neither seam meets the cut: the seam about the axis is outside the cut's half turn, and the tube's seam is outside the cut's band of the tube. There the cut is a ring of the tube face, and not part of its outer.

## Why

`ScaledFace` keeps a ring as its `(|2A|, P)` alone, a deduction from the area the outers share (module docs: subtraction can only understate the intersection). So:

- the pad inside the cut lies inside the tube's outer, its outer and the tube's meet, and no reading proves them apart: the area reading's margin is negative and the pair is undecided, where the answer is `Empty`;
- the pads on the tube share an area with it, but the ring's area, half the tube's top, is more than the area the outers share, so the margin is negative again.

Where a seam meets the cut, the cut is part of the tube's outer, and every pose answers.

A reading that places a ring, so that a region inside the hole is apart from the face, would answer these. The interior witness reads rings where they are stored (`work/charttail/the-interior-witness-rung-reads-a-ring-where-it-is-stored-not-in-its-outer-loops-sheet.md`), but it is built for planes only.
