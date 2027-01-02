---
id: a-ball-centred-on-a-cylinders-wall-refuses-its-cut-in-at-some-poles
kind: issue
title: A ball centred on or near a cylinder's wall refuses its cut-in as undecided at some turns of its poles, on a round post and a leaned one alike
status: open
opened: 2026-12-28
priority: P2
cost: M
refs: [a-loop-cut-in-refuses-where-the-marchs-tube-is-too-coarse-to-place-the-cut]
---

A small ball let into a post's wall off every edge is cut in along a meridian that
the two walls' loop crosses. With the ball's middle on the wall and its seam clear
of it, the cut-in is undecided and the operation refuses: `Sphere(CutIn)`, its margin
read from −0.062 to 0.064 m.

**An upright round post refuses the same poses in the same numbers**, so this is the
cut-in's own and not an elliptic wall's. Found by the review of the leaned posts
(branch `lathe/review-d`, `review-d/review-report-d3.md`, probe `rd_cut_in_rate` in
`review-d/probes/d3/rdc.rs`), at a post of radius 1 and height 2 and a ball of radius
0.15 at its middle height, at the angle 4.0 round it:

| the ball's middle | poles drawn | refuse |
|---|---|---|
| on the wall | 40, spread evenly over the sphere | 1 |
| 0.05 outside | 12, turned round in the wall's tangent plane | 5 |
| 0.05 inside | the same 12 | 10 |

0.1 outside or inside, all 12 build.

**Why (read by the review)**: `InteriorCutRead::LoopHalf`
(`crates/topo/src/boolean/ops/interior_cuts.rs`, `read_loop_tube`) asks that every
piece of the loop's tube lie in the cut's half-plane, and a piece's box is wider
than the loop's distance from the ball's pole. With the middle on the wall the loop
is nearly a great circle, and its poles nearly on it.

The row in `refs` has the same reading refuse as decided, `OffHalf`, for a ball that
scrapes a wall. A finer tube near the pole would serve both; so would a meridian
chosen to keep the loop off the poles.

## Done when

The ball builds at every one of those poles whose seam is clear of the wall, on the
round post and on a leaned one, against the volume of the two circles' lens.
