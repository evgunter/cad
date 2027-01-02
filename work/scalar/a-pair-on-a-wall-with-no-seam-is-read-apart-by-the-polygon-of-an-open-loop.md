---
id: a-pair-on-a-wall-with-no-seam-is-read-apart-by-the-polygon-of-an-open-loop
kind: issue
title: The chart-region door reads two faces that share an area as apart, where a loop winds or where the two are drawn a period apart on a cone, a sphere or a torus
status: closed
opened: 2026-12-25
priority: P0
closed: 2026-12-25
pr: 11058
---


**The wrong answer.** `glued_pair_overlap` and `chart_region_overlap`
(`crates/topo/src/chart_region.rs`) answered `Empty`, a proof that the
two faces share no area, for faces that share one. It has two causes.

## A loop that winds was read as a polygon

`loop_uv_polygon` took each loop's chart points, as its lift places them,
and joined the last to the first. A loop that runs round the surface does
not close in the chart (`Lift::closes_in_chart`), so that polygon bounds
no region of the face. Where the rim is level the polygon has no area and
the orientation check refused it (`DegenerateLoop`). Where the rim is
stepped it has one, and the pair was read by it.

The body is `topo::test_support::seamless_drum` with a corner cut from its
top and one from its bottom by two subtractions, against a block with the
matching hollow. Both are finished. Over 40 blocks and 32 pairs of cuts,
688 pairs share an area by construction, and on main at `9b3929cc23f` they
read:

| answer | pairs |
| --- | --- |
| `SeamBranch` | 439 |
| `Empty`, wrong | 137 |
| `DegenerateLoop` | 88 |
| `Escalated` | 21 |
| `TouchingBoundary` | 3 |

## Two loops drawn a period apart were compared where they are drawn

`seam_gate` refuses a pair whose loops do not fit one period-wide window.
It asked a cylinder only, and passed every other kind by a comment that
said the arm gate refuses them. PR 1398 (2026-09-01) gave the sphere, the
cone, the torus and the spline charts arms, and the comment was not read
again. Pairs of trims of one wall, on main, whose shared cells are known by
construction (the review's tables):

| wall | pairs sharing an area | `Empty`, wrong |
| --- | --- | --- |
| cylinder with a seam | 5265 | 0 |
| cone with a seam | 5265 | 792 |
| torus, one belly wall | 5265 | 516 |
| sphere zone with a seam | 5265 | 388 |
| whole torus | 4193 | 144 |
| ball with its poles | 5116 | 88 |
| cone to its apex | 5116 | 96 |
| cone band with no seam | 3913 | 114 |
| drum with no seam | 3913 | 0 |

No pair of either cause that shares nothing read `PositiveArea`.

## What it reached

- **No body was seen to pass a gate by it.** A whole ring torus in its
  matching cavity, every wall of both on one surface record, read a wrong
  `Empty` in 390 of 432 poses, and `validate_pseudomanifold` refused all
  432.
- **`finish` refused a true record as `StaleContactDeclaration`**, which
  says that the faces do not touch, in all 390, and on the stepped drum, and
  of a pad on a donut, notched or whole, revolved from one full circle.
- **The census's one-record arm said nothing of a true contact**
  (`one_record_overlap`, which takes `Empty` as final): with loops that
  wind read as polygons, in 3 of 90 drum poses and 9 of 90 cone-band poses;
  with them refused, in none and 2, the 2 being the seam gate's.
- **What refused those bodies is one finding that read none of these
  pairs**: the cross-solid backstop's `CensusUndecidable`, "they touch at a
  curved face or edge, and the check cannot yet tell which side each is
  on" (`CurvedUnread::Unreadable`, `crates/topo/src/link.rs`). Whoever
  builds that reading takes this net away.

## Closed by PR 11058 (2026-12-25)

A loop that winds refuses as `ChartRegionError::LoopWinds`, read from the
lift before any polygon is. The seam gate asks every channel the chart
closes in, by one match over the kinds, its excess metred at the greatest
arm over the pair's window. Rows:
`crates/sweep/tests/a_loop_round_its_wall_bounds_no_chart_region.rs`, and
`a_pair_drawn_a_period_apart_refuses_in_every_channel_that_closes` and
`an_excess_is_metred_at_the_greatest_arm_of_the_pairs_window` in
`chart_region.rs`.

Both are refusals: reading such a pair is
`work/charttail/a-pair-across-a-seam-or-on-a-wall-with-none-is-unread-by-the-chart-region.md`.
