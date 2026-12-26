---
id: a-chart-images-speed-is-spelled-again-in-chord-join-and-props-spiric
kind: issue
title: A chart image's speed bound is spelled again outside Pcurve::speed_bound: topo's chart_v_du and props::spiric's span_rates
status: open
opened: 2026-11-14
priority: P2
cost: M
---

Filed by TESSLANE's `one-chord-rule-over-each-boundary-images-speed-bound`,
whose fix pass found it. Not scheduled.

## What

`geom_brep::Pcurve::speed_bound` (`pcurve_cache/speed.rs`) is a chart
image's per-axis speed bound, in `f64`. Two readers spell parts of it
again, at their own scalar:

- `topo::chord_join::chart_v_du` bounds a harmonic image's `v` variation
  as `(√(pa.y² + pb.y²) + |pl.y|)·Δt`, generic over the scalar, with a
  `PCERT_RADIAL_PAIR_MUTANT` site; its comment says it re-spells
  `geom_brep::harmonic` because those helpers are crate-private.
- `geom_brep::props::spiric::span_rates` bounds a spiric wall image's
  azimuth rate over a window as `√(S² − r²)/ρ_lo`, in interval
  arithmetic. The speed bound reads the same module's window rates per
  piece (`props::spiric::image_rates`), so the two share their pieces'
  reading but not their door.

## Fix

A speed bound at the scalar each reader needs (generic, or at
`Interval`), read by both; or a statement of why each must stay its own.

## 2026-11-14 — `props::spiric::image_rates` (from the chord rule's second review)

The spiric image's speed bound reads `props::spiric::image_rates`, which adds two more spellings to the same module: the paired azimuth rate `√(S² − r²)/ρ_lo` is now written twice in `props/spiric.rs` (`span_rates` and `image_rates`), and `image_rates`' "apart" reading `r·|d|·sup|sin t|/(ρ_lo·f_lo)` re-derives `geom::spiric_rate_bounds`' `r·|d|·sin/f`. The dependency runs from `pcurve_cache::speed` into a properties module for a fact about a chart image. The fix above takes these too: one home for the spiric's window rates, read by the quadrature and the speed bound alike, beside the image rather than inside `props`.

## Merged from `chord-join-spells-a-harmonic-images-speed-bound-beside-geom-brep` (2026-12-24, tracker clean-up)

For the `chord_join` site, `Pcurve::rate_box` (the signed rate over a piece, at every scalar) now holds the same derivative's enclosure. `chart_v_du` can read its magnitude over the span, with no new door. The `topo-v-var` mutant site moves with it.

Band P3 → P2 (2026-12-24) with the merged row, which was P2.

## The `chord_join` site is gone (2026-12-24)

`chart_v_du` and its `topo-v-var` mutant site are removed: a wall
island's turn is read by the planar reader on the wall unrolled
(`crates/topo/src/loop_winding/wall.rs`). The length of a tilted section
there is bounded by `Wave::length_hi`, a mean and no sup of the speed, so
it is not this quantity spelled again. The `props::spiric` site stands.

## Read 2026-12-26 (nothing run)

Who reads the `span_rates` spelling? Nobody in this repository: a search of the
whole checkout finds its definition in `crates/geom-brep/src/props/spiric.rs`
and one doc link to it in the same file, and no call. It is `pub`, so only a
caller outside the repository could reach it.
The live azimuth-rate spelling is `image_rates` (same file), read by
`pcurve_cache/speed.rs`. Both already read `window_rates`.
Next step: delete `span_rates` and re-point the doc link. What is left of the
row is then where `image_rates` lives, and its "apart" reading beside
`geom::spiric_rate_bounds`.
