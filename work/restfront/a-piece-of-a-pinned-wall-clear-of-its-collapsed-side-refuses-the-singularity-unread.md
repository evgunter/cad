---
id: a-piece-of-a-pinned-wall-clear-of-its-collapsed-side-refuses-the-singularity-unread
kind: issue
title: A piece cut off a pinned loft's wall, clear of the wall's collapsed side, refuses ChartSingularityUndecided, so a pinned loft does not finish when a brick takes its pinned corner off
status: closed
opened: 2026-12-24
priority: P1
cost: M
refs: [a-closed-collapsed-side-has-no-turn-or-side-reading, the-region-arm-is-silent-on-spline-faces-and-off-admits-edges]
closed: 2026-12-30
pr: 12336
branch: restfront/collapsed-side
---

Filed by LATHE's `lathe/ringed-spline-face`, measured on PR 10291's head
(45b652a5a), ε 1e-9, `f64`.

## What

A corner that two sections of a loft share is one point, so each wall beside
it has a collapsed side in its chart. Loft the square `[−1, 1]²` to its image
turned 0.5 about the axis through the corner (−1, −1, 0) along (1, −1, 0)
(`sweep::test_support::pinned_square`, `rigid_places`, `turn_about`), and take
`x ∈ [−0.3, 0.4]`, `y ∈ [−1.5, −0.7]`, `z ∈ [−0.5, 0.1]` as the brick. The
difference and the union build. The common part refuses at the result gate:

`ResultInvalid { NotFinished { ChartSingularityUndecided { face, point:
Side(ChartSide { fixed: U, end: Low }), reading: SplineSide } } }`

So does a brick wholly inside the wall (`x ∈ [0.3, 0.5]`, `z ∈ [0.12, 0.2]`),
and every operation with a slab that cuts the loft right through. In each,
one result face is a piece of the wall that the cut parted from the pinned
corner. The corner is a point of the wall's surface and not of that face.

**The worst case is cutting the pinned corner off.** The brick `x, y ∈ [−1.5,
−0.6]`, `z ∈ [−0.5, 1.5]` holds the corner. The difference and the union both
refuse, once for each wall beside the corner, and the common part, which keeps
the corner, builds. A larger brick (to −0.2) does the same. (Found by the review
of PR 10537, and run again on that PR.) That review met the refusal at ε 1e-6
and 1e-12 as well, and on a pinned circle and a curved pentagon.

P1: verb breadth past the everyday shapes (`work/README.md`, Priority).

## Why

`crates/topo/src/validate.rs`, tier 3's check 6 on a chart's singular points:
where no vertex or edge of the face lies on the point, it asks
`one_region::door_side` which side of the face's boundary the point is on.
No door reads a cut on a spline chart, so the answer is `None`, and a
collapsed side with no answer is `Undecided::SplineSide`.

## What would close it

The face's trim places a chart point already (`topo::spline_trim`,
`Trim::place`), and a collapsed side is a segment of the chart: the point is
off the face where the whole segment is decided outside the trim, and inside
it where one place of the segment is.

**Met on an egg (SPLINEWALL, 2026-12-26).** Measured on `splinewall/ovoid-probe` (`8ad512f803`, not for merge), release, ε 1e-9, bodies about 1 m tall: an egg with an unweighted
meridian refuses this at every cut that parts a pole from its wall, level cuts
and slabs included. `the-egg-and-the-elliptic-prism-meet-the-bar` waits on it.

**This is what stops an egg's level cut (SPLINEWALL, 2026-12-26)**, but for one
pose (`a-level-cut-of-an-egg-low-on-its-wall-refuses-its-rings-description`). Measured
with `splinewall/pole-turn`, `splinewall/dual-pole` and `splinewall/seam-ring`
(`171d5690e74`) merged, `f64`, ε 1e-9: the piece clear of a pole refuses
`ChartSingularityUndecided { Side(V, Low), SplineSide }`. With only that arm
switched off, four level cuts are right against the closed form
(`topo::test_support::PoledWall`):

| body | plane z | below | above |
|---|---|---|---|
| egg in one wall, its edge on the seam | 0.5 | 0.665332665 | 0.407212127 |
| egg in one wall, its edge 0.3125 of a turn off | 0.8 | 1.035631056 | 0.036913737 |
| egg in two walls | 0.5 | 0.665332665 | 0.407212127 |
| cup | 0.5 | 0.662614032 | 1.591405883 |

## Closed

Closed with `a-spline-wall-cut-clear-of-its-collapsed-side-refuses-at-rest`,
which says how the point is placed. The three combinations of the pinned loft
with each brick above build, with the volume between their planes (`sweep`
`a_wall_cut_clear_of_its_collapsed_side`).

`Trim::place`, the lead above, does not answer here: it holds a chart point off
the trim by the chart's least stretch, which is zero at a collapsed side, so it
never decides there.
