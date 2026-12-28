---
id: a-brick-just-inside-the-band-off-a-cut-round-loft-ends-in-an-invalid-result
kind: issue
title: A brick 0.99 zeros off a cut round loft's face refuses as an abort in one order
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-26
---

Found by the review of PR 10867, as a pose at 0.9 zeros that ended in
`ResultInvalid`. That part is cured: the wall's joint is closed by the chart's
stretch where the step lies (`JointStep::decide`,
`crates/topo/src/pcurves/decision.rs`), and 0.85 to 0.95 build with their
volume and points. A step past a seam still reads the whole net's stretch.

## What was left

The round loft of `crates/sweep/tests/a_brick_through_what_a_cut_took_from_a_loft.rs`,
kept at `x ≤ 0.3`, united with the brick
`[(0.3 + d, 1.3), (0.5, 2), (0.5, 1.5)]`, by `d` in zeros:

| `d` | the loft first | the brick first |
|---|---|---|
| 0.97 | `EdgeUndescribed` | builds at 1e-6 and 1e-9, `Escalated` at 1.37e-12 |
| -0.97 | builds at 1e-6 and 1e-9 | `OneRecordUncertified` at 1e-6 and 1e-9, `Escalated` at 1.37e-12 |
| 0.99 | `Join`, by the vertex's margin | `ResultInvalid` (`FitGap`, a limit); `Escalated` before PR 11224 |
| -0.99 | `Join`, by the vertex's margin | `OneRecordUncertified` (`TubeNotOneArc`); `Escalated` before PR 11224 |

The last two lines are the same at 1e-6 and 1e-9, and
`a_brick_just_inside_the_band_off_a_round_lofts_cut_joins_it` holds it.
-0.97 with the loft first was not run at 1.37e-12.

## The `Join` at 0.99

The refusal is `Euler(DescriptionUncertified { edge: Minted, error: Escalated
{ check: EndpointStart, margin 1.0135e-9 } })`, at ε 1e-9.

- The brick's face stands 0.99 zeros from the rim's vertex, which is taken as
  on it. The chord the join mints runs from that vertex along the curve where
  the face cuts the wall. The wall is not square to the face, so that curve
  passes farther off: 1.01354 zeros by the loft's own radii (`y` moves 0.2372
  for one in `x` there, and 0.4111 for one in `z`, so
  `0.99·√(1 + 0.2372²/(1 + 0.4111²))`), as the refusal measures.
- It stood as an abort because a chord's end that misses its vertex was read
  as the marched curve's own miss, which it can be: beside a shallow crossing
  that is up to 15 ε (PR 11608's review).

**It is a limit now.** Where an end on a marched carrier reads in band, the
vertex's own distance is read off the two faces and not the carrier
(`off_the_section`, `crates/topo/src/chord_join.rs`): from the line that
their tangent planes at its feet meet in. In band by itself, it is the
input's margin and is refused by that number, 1.01354 zeros here. Otherwise
the fit missed, and the kernel's fault stands, as at the rod beside a cone's
rim (`work/sectcone/a-crossing-near-a-cone-faces-rim-refuses-at-the-minted-edges-description.md`).

## The two at 0.97

One cause: the edge between the brick's face and the wall refuses
`PlaneNurbs(TubeNotOneArc { rungs: 1, cause: Short })`, which has its own row,
`a-brick-near-the-band-off-a-cut-loft-has-an-edge-not-shown-to-be-one-arc`.
`EdgeUndescribed` is the output's description pass meeting it, and
`OneRecordUncertified` the move of the brick's face onto the cut's plane.
Both are typed limits. The second was an abort that called itself a kernel
defect.

## Closed

No pose here ends in an abort or an invalid result. The edge at 0.97 stays
open as its own row, above.

**2026-12-27, the brick first at ±0.99** no longer reads `Escalated`: the edge is
read on the rim, at every ε, and the pose refuses later, as a limit. So does
-0.97 at 1.37e-12. The table above is as it was at the closing; what stands is in
`a-brick-just-inside-the-band-off-a-cut-loft-is-refused-by-its-results-checks-in-one-order`.
