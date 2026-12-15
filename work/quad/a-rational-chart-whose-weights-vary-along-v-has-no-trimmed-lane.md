---
id: a-rational-chart-whose-weights-vary-along-v-has-no-trimmed-lane
kind: issue
title: A rational spline chart whose weights vary along v refuses at the trimmed lane, whose rational arm integrates N/w³ in v exactly
status: closed
opened: 2026-11-29
priority: P0
cost: M
closed: 2026-12-15
pr: 9339
branch: quad/rational-along-v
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

## Closed (2026-12-15, PR 9339)

**The face.** The refusing face is either of the long leaf's two lofted
blade walls (`leaf_a`'s ridge and keel walls as the union carries them),
a bidegree (3, 2) NURBS. Its `v` is the profile arc, three control
points with weights `1, w, 1`; its `u` is the loft, 25 control columns
over 22 spans on non-uniform knots. The middle weight `w` is the
section arc's: the profile's arc angle changes along the leaf, and the
skin fit interpolates `w` along the loft, from 0.804 at the root
through 0.92–0.95 to 0.80 at the tip on one wall, and 0.895 to 0.989 to
0.923 on the other (the first nine root columns of the first wall agree
only to about 1e-7, the fit's noise). So the weights vary both ways:
neither a torus patch nor a transposed loft. Each result face is the
whole chart less a small notch at the root (two `General` chords),
seven chords in all.

**The routes** (`props::quad::trimmed`, `trimmed_patch_face_rounds`):

- weights exactly constant along `v` (the C6 structure, bit-equal): the
  exact inner rule, as before;
- weights exactly constant along `u` and the `u` degree inside the exact
  window: the same arm on the transposed net and chords
  (`PatchNet::transposed`, `TrimChord::transposed`); the normal and the
  winding both flip, so flux and area are unchanged, and the answer is
  the untransposed chart's to the bit;
- otherwise, weights equal along `v` only to rounding included: a
  composite inner `v` rule, midpoint cells with the `h³/24·f_vv`
  remainder (`column_midpoint`), `G_uu` by its cell means of `f_uu`
  (`column_mean`), the cells doubling per round from
  `INNER_INIT_PIECES`. The direction is the one whose columns cross
  fewer knot spans of the trim box (`reads_transposed`); wall 8 reads
  down its one-span profile.

Each inner cell is priced (`w_trimmed_rational_inner`, measured) on top
of the rational piece, so the run's budget sees it. Uncertifiable input
still refuses typed (non-positive weights, the monotone-piece refusal
when the quotient's tangent hull loses the chord's direction).

**Rows** (red on main by stand-in: the rows use the new transposition
helpers and do not compile on main, so a scratch test on `a41ea9fd6c`
built each row's chart and ran the lane, and every one refused with
`TRIM_RATIONAL_ALONG_V`):
`a_wall_whose_weights_lie_along_v_is_read_transposed`,
`a_nurbs_sphere_and_torus_trimmed_by_a_general_row_hold_their_closed_forms`,
`the_composite_inner_arm_holds_the_reference_across_charts_and_regions`,
`the_composite_inner_arms_remainder_holds_the_reference_and_narrows`,
and `a_constant_weight_chart_is_measured_as_its_polynomial`'s varying
case. `the_composite_inner_rules_remainders_are_read_over_the_cell` holds
both remainder reads to enclosures over the cell: sampling `f_vv` or
`f_uu` at the cell's midpoint reds it (planted and measured; the first
also reds the across-charts row). Lily wall 8 builds at ε 1e-9 (`lily::wall8_measures`, its volume
held to its mesh's).

The time the entering round's area costs on such a long chart is
`the-trimmed-lanes-area-rule-reads-a-long-rational-chart-for-a-minute`.

