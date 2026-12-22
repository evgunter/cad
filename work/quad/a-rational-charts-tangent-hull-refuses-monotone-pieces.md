---
id: a-rational-charts-tangent-hull-refuses-monotone-pieces
kind: issue
title: A rational chart refuses trim pieces as not monotone where its unit-weight net certifies them: the quotient rule widens the tangent hull piece_monotone reads
status: closed
opened: 2026-11-30
closed: 2026-12-22
priority: P2
cost: M
---


Filed from PR 7881's review (reviewer B).

## What

`props::quad::trimmed` `piece_monotone` bounds a piece's metric rate
below by the chart's tangents over the piece box (`Chart::tangents`). On
a rational chart those are the quotient rule `S_u = (A_u − S·w_u)/w`,
`S_v = A_v/w` over interval enclosures, and the dependency widens them
until no component keeps a sign. The rate is then 0 and the piece refuses
`TRIM_NOT_MONOTONE` at modest weight ratios. Reviewer B's (2, 3) chart
with weights `1, 6, 0.2, 4, 1` refuses where the same net at unit weights
certifies. `the_rational_arm_holds_the_reference_across_charts_and_regions`
pins two such refusals ("near the top" on the (2, 3) chart and on the
`1 : 10⁻⁶ : 1` chart). The refusal text now names this cause beside the
cusp.

## Fix

Read the rate where it does not lose the direction: `S_u·ĉ` through one
quotient (`(A_u·ĉ − S·ĉ·w_u)/w`), or `(A_u×…)` forms that keep `w > 0`
out of the dependency, or the quotient statement's own hull of the
directional derivative per block.

## Closed (2026-12-22, PR PR2NUM)

The predicate is retired (Ev's decision on PR 9765). `piece_monotone`, its chart-rate margin and `TRIM_NOT_MONOTONE` are gone, and nothing reads a piece's tangent hull through the chart any more. A trim image block's lune pad takes the winding factor ⌈p/2⌉ unless every control leg's advance along the block's chord is certified positive in the IMAGE's own coordinates (`PolyBlock::lune_winding`). That reading never touches the chart, so a rational chart's quotient-rule widening cannot refuse a piece. The rational arm's reference row (`the_rational_arm_holds_the_reference_across_charts_and_regions`) now refuses none of its runs, and the two it refused enclose the reference.
