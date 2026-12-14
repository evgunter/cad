---
id: a-rational-chart-whose-weights-vary-along-v-has-no-trimmed-lane
kind: issue
title: A rational spline chart whose weights vary along v refuses at the trimmed lane, whose rational arm integrates N/w³ in v exactly
status: open
opened: 2026-11-29
priority: P0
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
typed (`TRIM_RATIONAL_ALONG_V`). A loft or sweep wall has its weights
from the profile direction alone, which the loft lays along `u`; a
shipped body reaches the refusal all the same (lily wall 8, below).
Other charts that would: a NURBS sphere or torus patch (weights varying both ways) from a STEP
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

## A shipped body reaches it: lily wall 8 (2026-12-11, SECTARMS `sectarms/join-spline-edge-in-face`)

Re-banded P0. The curved demo joins' umbrella row
(`work/splice/curved-demo-joins-build.md`, P0) is now parked on this row,
and a blocker inherits the band of what waits on it.

Once the slit reads a carrier against a spline face (`slit::chart_crosses`),
lily wall 8's union (`demos/tour/src/lily.rs` `wall_probes`: the lower
stem's torus tube ∪ the long lofted leaf) builds at ε 1e-9, at the
tour's `f64`. Its result gate then refuses: `ResultInvalid { NotFinished {
VolumeUncomputable { solid: SolidKey(1v1), source: Face { face:
FaceKey(3v3), source: QuadratureUnsupported { what: TRIM_RATIONAL_ALONG_V
} } } } }`. So a body the tour builds does reach the refusal, against
this row's first reading that none did. Which face it is was
not read: the refusal hands back no view of the result. It is the
leaf's lofted blade wall or the stem's tube as the result carries it.
The first step of this row is to read that face's chart, and why its
weights vary along `v`.
