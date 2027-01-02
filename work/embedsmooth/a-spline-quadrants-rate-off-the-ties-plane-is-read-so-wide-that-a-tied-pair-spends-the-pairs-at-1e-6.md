---
id: a-spline-quadrants-rate-off-the-ties-plane-is-read-so-wide-that-a-tied-pair-spends-the-pairs-at-1e-6
kind: issue
title: A spline quadrant's rate off the tie's plane is enclosed so wide that a tied pair is certified only in a cell too short, and spends the pair budget at ε 1e-6
status: open
opened: 2026-12-26
priority: P3
cost: M
---

## Finding

Found in the review of PR 11171 and traced on its branch. A good pair of lofted
walls, which meet at one vertex on the two sides of a tie's plane, spends the
65 536 cell pairs and refuses `Budget` at ε 1e-6. At 1e-9 it holds.

The body is that of `sweep::all
self_intersection_proves_injectivity::a_leaning_cut_through_a_lofts_section_parts_the_walls_at_its_corners`:
a loft of three equal lunes, cut by a plane leaning 0.2 through its middle
section. The pair is `11v1` with `15v1`, with the body turned 0.7 about
`(1, 2, 3)`. As built it holds at 1e-6 too, in 42 splits. The review found the
same stop as built at lean −0.2 (`6v1` with `15v1`) and at lean 0.1.

**What happens.** At the vertex the two walls leave the tie's ray with relative
bend 1/2 per metre, so they are within the band of each other out to about 6 mm
(`x²/4 = 10 ε`). The tie (`injective.rs`, `tied_parted`) has to certify a cell at
least that long, and then distance clears the rest. It does not:

- In the cell where `11v1` is 0.0039 of its chart wide (12 mm), the sliver
  `15v1` is a quadrant of 0.0039 by 0.028. Its sine off the tie's plane is
  about 0.21 at the vertex, and is enclosed as `[-0.025, 0.579]`, so no side is
  decided (`tied_read`, `departing`).
- One halving later it is `[0.074, 0.389]` and the pair is certified, in a cell
  where `11v1` is 0.00195 wide, about 6 mm. The cell of `11v1` next to it is
  still within the band, holds no vertex, and splits until the budget ends.

So whether the pair holds turns on where the halvings fall, and a pose moves it.

**Why so wide.** A quadrant is an affine frame, whose partials are the chart's
interval jet over the frame's footprint (`Presented::partials`), and the
separator's rate is that jet dotted with the plane's normal. Over 2 by 2 pieces
of the same quadrant the sine is `[0.085, 0.370]`, and over 8 by 8
`[0.175, 0.248]`.

## What would fix it

Enclose a spline quadrant's rates more narrowly: by the hull over a few pieces of
the rectangle, or off the net's own derivative over the footprint, which the
knot domain does not always hold. Pieces were tried in `tied_read` for the sine
alone. In fixtures of unit speed they moved nothing, because there the arms'
second derivatives are as wide and stop the tie first, so a fix has to
narrow both. It was not asked of the body.

The test above is pinned red at this stop at ε 1e-6.

**The pin is stale** (2026-12-29, main `2929bc5b02`, ε 1e-6): `a_leaning_cut_through_a_lofts_section_parts_the_walls_at_its_corners`
still stops on the pair budget when turned, on `FaceKey(11v1)` and `FaceKey(13v3)`, where its pin names
`FaceKey(15v1)`. So the row is red at 1e-6. Whether the two keys are the same wall was not read.
