---
id: a-rational-chart-whose-weights-vary-along-v-has-no-trimmed-lane
kind: issue
title: A rational spline chart whose weights vary along v refuses at the trimmed lane, whose rational arm integrates N/w³ in v exactly
status: open
opened: 2026-11-29
priority: P2
cost: M
---


Filed by `quad/rational-trimmed-arm` (the row
`a-rational-spline-face-with-a-general-row-has-no-volume-lane`).

## What

The trimmed lane's rational arm (`props::quad::trimmed`, `Quotient::of`)
takes a rational chart only when its weights are constant along `v`:
then `f = N/w(u)³` and the inner rule integrates `N`, `N_u` and `N_uu`
exactly on each `v` span, the quotient rule in `u` carrying them through
`w` (`QuotientIntegrand`). A chart whose weights vary along `v` refuses
typed (`TRIM_RATIONAL_ALONG_V`). Every loft and sweep wall the kernel
builds has its weights from the profile direction alone, which the loft
lays along `u`, so no shipped body reaches the refusal. A chart that would:
a NURBS sphere or torus patch (weights varying both ways) from a STEP
file, trimmed by a `General` row; a skin fit of degree ≥ 2 whose solve
returns its weights equal along `v` only to rounding (the rational patch
lane's docs say the same of its exact-`v` arm).

## Fix

Two routes, by what the chart allows:

- weights constant along `u` instead: Green's theorem with the roles of
  `u` and `v` exchanged, which is the same arm on the transposed net and
  the transposed chords (the normal and the winding both flip, so the
  flux does not);
- weights varying both ways: the inner `v` integral is no longer exact,
  so it takes its own composite rule with an `f_vv` remainder, the
  rational patch lane's composite arm on the column `[p, q] × [v₀, ℓ]`.
