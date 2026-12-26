---
id: a-brick-just-inside-the-band-off-a-cut-round-loft-ends-in-an-invalid-result
kind: issue
title: A brick 0.99 zeros off a cut round loft's face refuses as an abort in one order
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Found by the review of PR 10867, as a pose at 0.9 zeros that ended in
`ResultInvalid`. That part is cured: the wall's joint is closed by the chart's
stretch where the step lies (`JointStep::decide`,
`crates/topo/src/pcurves/decision.rs`), and 0.85 to 0.95 build with their
volume and points. A step past a seam still reads the whole net's stretch.

## What is left

The round loft of `crates/sweep/tests/a_brick_through_what_a_cut_took_from_a_loft.rs`,
kept at `x ≤ 0.3`, united with the brick
`[(0.3 + d, 1.3), (0.5, 2), (0.5, 1.5)]`, by `d` in zeros:

| `d` | the loft first | the brick first |
|---|---|---|
| 0.97 | `EdgeUndescribed` | builds at 1e-6 and 1e-9, `Escalated` at 1.37e-12 |
| -0.97 | builds at 1e-6 and 1e-9 | `OneRecordUncertified` at 1e-6 and 1e-9, `Escalated` at 1.37e-12 |
| 0.99, -0.99 | `Join` | `Escalated` |

The last line is the same at 1e-6, 1e-9 and 1.37e-12, and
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
- It stands as an abort because `JoinError::refusal`
  (`crates/topo/src/chord_join.rs`) reads every `Euler` refusal as a kernel
  fault. `CertifyError::built_standing` would sort it, and needs to know
  whether the chord's carrier is fitted, which the operator's refusal does
  not carry.

## The cure of the `Join`, waiting on ONEROUND

`oneround/rim-near-a-node` (cf17502e506) changes the same refusal: a chord's
end off its vertex is ranked by its margin where the carrier is exact, and
stays the kernel's fault on a marched one, whose own miss of the curve can
be what was measured. Its review found up to 15 ε of that beside a shallow
crossing. The chord here is marched, so by reading it still aborts there.

On top of it, the vertex decides whose the margin is: its distance off each
of the two faces, with the angle they cross at, gives how far it stands from
the curve they meet in. Over ε by itself it is the input's margin, as here at
1.01354 zeros. Otherwise the fit missed, and it is the kernel's.

## The two at 0.97

One cause: the edge between the brick's face and the wall refuses
`PlaneNurbs(TubeNotOneArc { rungs: 1, cause: Short })`, which has its own row,
`a-brick-near-the-band-off-a-cut-loft-has-an-edge-not-shown-to-be-one-arc`.
`EdgeUndescribed` is the output's description pass meeting it, and
`OneRecordUncertified` the move of the brick's face onto the cut's plane.
Both are typed limits. The second was an abort that called itself a kernel
defect.
