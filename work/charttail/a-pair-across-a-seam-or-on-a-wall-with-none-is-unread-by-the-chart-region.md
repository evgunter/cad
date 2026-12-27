---
id: a-pair-across-a-seam-or-on-a-wall-with-none-is-unread-by-the-chart-region
kind: issue
title: The chart region refuses two faces drawn on different branches of a closed chart, or on a wall whose loops wind, though their shared area is there to read
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P1
cost: M
branch: charttail/a-copy-a-period-over
pr: 11781
---


`chart_region.rs` reads a pair's shared area off two polygons in one chart, compared where they are drawn. It refuses two shapes of pair whose contact is there:

- **`SeamBranch`** (`seam_gate`): the pair's hull is over a period of a channel the chart closes in. The two may share an area or be truly apart.
- **`LoopWinds`** (`loop_uv_polygon`): a loop runs round the surface, so it is an open chain in the chart and bounds no region of it.

## What it reaches

`finish` refuses a true record of such a pair as `CensusUnsupported`, and the at-rest census leaves the two solids undecided. Both are pinned in `crates/sweep/tests/a_loop_round_its_wall_bounds_no_chart_region.rs`.

Two everyday poses, for which this is P1 (verb breadth past the everyday shapes):

- **A ring at rest in its groove.** Of 432 poses of a ring torus in its matching cavity, 426 refuse every pair of walls that share an area.
- **A pad in the notch of a donut.** The donut is one full circle revolved, with a notch cut from it. A pad that stands in the notch shares nothing with the tube, and the pair refuses in 3 of 3 poses. It read `Empty`, rightly, before the gate asked a torus.

A torus's tube seam and a closed spline's do not move when the part is turned about its axis, so there the caller has no way round it.

What comparing the copies a period apart would win back, in the tables of
PR 11058's review (pairs of trims of one wall; each wall has more than 5,000
pairs that share an area). These read `PositiveArea`, rightly, where the pair
was compared as it was drawn, and refuse as `SeamBranch` since the gate asks
every kind:

| wall | right answers lost |
| --- | --- |
| sphere zone with a seam | 229 |
| torus, one belly wall | 221 |
| cone with a seam | 195 |
| ball with its poles | 20 |
| cone to its apex | 20 |

## What closing it takes

- For `SeamBranch`: read the one face against each copy of the other, moved by the whole periods at which their hulls meet. The pair shares an area where one copy does, and is `Empty` only where every copy is.
- For `LoopWinds`: the region between two winding loops over one period, cut at a chosen place, or the band's own reading.

## Read 2026-12-26 (nothing run)

Where the `SeamBranch` half would go, in `crates/topo/src/chart_region.rs`. The caller of `seam_gate` takes the pair's window (`pair_window`), certifies the lower arms over that window (`certified_arms`), gates, then builds two `ScaledFace`s and calls `shared_area`. The gate's own refusal is one loop at its end, a channel at a time, through `seam_span_over`.
So a shifted copy has to be made before the window is taken, not after the gate: the window and both arm readings are of the pair as drawn, and moving one face by a period changes them. The number of copies is per channel, and a torus closes in both.
`seam_gate` also answers the `LoopSides` that `ScaledFace::build` needs, which depends on the surface alone and not on the drawing, so it can be read once for all copies.

## Closed

The `SeamBranch` half landed on `charttail/a-copy-a-period-over`. The `LoopWinds` half needs a choice of where to close a band, and is its own row: `a-face-whose-loops-wind-round-its-wall-is-unread-by-the-chart-region`.

**What landed** (`crates/topo/src/chart_region.rs`). `seam_gate` answers the copies of B to read A against, B moved by whole periods per channel that the chart closes in (a torus's two channels, product of the two lists): every copy whose outer's hull comes within half a period of A's (`copies_near`, counted at `f64` with that half period as slack), whether or not the pair fits one period-wide window as drawn, so that a copy that touches A is read beside the one that overlaps it. `overlap_of_uv` reads each copy over its own window and arms, and `across_copies` answers `PositiveArea` where one copy shares an area, `Empty` only where every copy is apart, and otherwise a copy's refusal. `LoopSides` is read once. A face whose own outer is over a period still refuses `SeamBranch`. Shifts go through `Period::moved`: outward-rounded at `Interval`, a posed sum taken as exact at `f64` (`[simple.conditioned]`), and an end of a spline's domain moved one period is the other end itself. The interior witness, which reads the faces as drawn and is built for planes, is asked only of the copy that is B as drawn.

**Pins.**

- `chart_region/seam_fuzz.rs` (topo): random pairs of chart rectangles, each on a branch of its own, on a cylinder, a cone, a cone to its apex, a sphere zone, a ball to its poles, a torus and spline nets closed one way and both ways, at `f64` and `Interval`, at ε default, 1e-6 and 1e-12, against the cells they share: rectangles up to a whole period wide, corners on a grid or a hair under a third of ε off it. `Empty` for a pair that touches is wrong, and so is a refusal for a pair across a seam that reading it as drawn answers right (an area, or apart by a cell). Zero wrong answers at effort 200.
- `a_touch_across_the_seam_refuses_in_either_order` (topo): the review's cases (a touch a turn on, a touch as drawn on the branch below, a strip a third of ε wide across the seam), both orders, `f64` and `Interval`, ε 1e-12 and 1e-6.
- `a_pair_drawn_a_period_apart_is_read_on_its_copies_in_every_channel_that_closes` and `an_excess_is_metred_at_the_greatest_arm_of_the_pairs_window` (re-pinned from SCALAR's refusals to the copy each reads), `a_pair_a_period_apart_reads_its_copy_and_one_branch_reads_as_drawn`, `r1_the_radius_lever_meters_the_seam_row_three_ways`, and `chart_region_r2_probes`' seam probe.
- `a_pair_no_single_window_serves_is_read_on_its_copies` (`topo/tests/mate5_cyl_eps_rung.rs`): the cylinder arm's decline on two arcs that overlap at both sides of the seam now answers, an area and, along the axis, none.
- `crates/sweep/tests/a_loop_round_its_wall_bounds_no_chart_region.rs`: the true record of a pad on a notched donut is read and kept by `finish`; a pad on a donut cut over half its top answers in one pose for each of three pads; SCALAR's `LoopWinds` rows are unchanged. Slow set: `every_pose_of_a_pad_on_a_cut_donut_answers_right` (432 poses: 270 answer, all right, 162 refuse, filed below; red below 270) and `every_pose_of_a_ring_in_its_groove_answers_right` (432 poses: none answer, all refuse `TouchingBoundary`, filed below; red on any other refusal); `a_ring_in_its_groove_passes_the_seam_gate` pins one of them past the gate.

**Filed from it.**

- `two-faces-that-each-wrap-a-whole-period-share-their-seam-edges-and-refuse-as-touching` (P1): the ring in its groove now passes the seam gate and stops at the outlines, since the tube and each groove wall share their sides on the seam about the axis.
- `a-face-with-a-hole-is-read-by-the-holes-area-alone-and-refuses-a-pad-in-or-beside-it` (P2): the 162 pad poses.
- `a-copy-left-out-of-the-seam-gates-walk-is-unread-where-a-turn-is-under-the-band` (P3): the half-period slack that lets `copies_near` leave copies unread holds only where half a turn at the least arm is over the band.

**Sweep** (the shape: two faces' chart drawings compared where drawn on a closed chart): `seam_gate`, the one hit, mended; `cylinder_pair_overlap`'s fold reads through the same pipeline and now reads copies after the fold; `clearance.rs` keeps no window on a periodic axis (`Windows::loops`); `cover.rs`'s `TurnWindow` is one face's window, widened to the turn where it spans one; `spline_trim.rs` and `cell_region.rs` already read a query's copies a period apart.
