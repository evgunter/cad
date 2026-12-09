---
id: a-span-heights-slack-not-the-operands-can-pick-a-narrow-refusals-standing
kind: issue
title: span_height's slack, not the operands, can pick a narrow refusal's standing: a width in the zero that reads a straddle refuses in band
status: open
opened: 2026-12-05
priority: P3
cost: C
refs: [tier-3s-tie-reads-a-lunes-width-four-times-too-wide-so-a-union-keeps-an-in-band-lune, a-lune-whose-carriers-have-no-closed-form-distance-is-read-at-its-vertex]
---

Filed 2026-12-05 by the EMBEDCORNER lune-width lane, from the single FULL review of PR 8281 (NOTE-2, `review/lune-width.md` on `embedcorner/review-lune-width` at `cead2a94c`).

## Finding

`geom_brep::span_height::span_height`'s bound from above is loose in two places:
- An ellipse span is bent at the curvature's global maximum, `a/b²` (`geom::carrier_speed::curvature_hi`). That is `(a/b)³` loose about the minor axis's ends, 8× in the review's probe with `a = 2`, `b = 1`.
- A circle span off a circle carrier sums the two bulges where their difference is the height.

So a lune whose true width is in the zero can read lower Zero, upper past the zero, a straddle, which `topo::tied_vertex`'s `lune` refuses `Narrow(TieGap::InBand)`: `[failure.taxonomy]` row 1 (the operands' ill-conditioning) rather than row 2 (unbuilt), chosen by the bound's slack, not by the operands. It refuses either way. Curve-alike pairs are left to the vertex for this reason. Pairs whose curvatures differ reach it only off the plane, since two coplanar circles meet tangent at both ends only when they are one circle.

## Fix

A tighter bound: the span's own curvature over the span (`geom::carrier_speed::curvature_hi_over`-shaped for a conic's run), and for a circle carrier the height of the span off the carrier read as the difference of the two sagittas over the shared chord.
