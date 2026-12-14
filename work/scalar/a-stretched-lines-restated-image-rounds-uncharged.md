---
id: a-stretched-lines-restated-image-rounds-uncharged
kind: issue
title: A stretched line's restated chart image rounds once, and its carried certificate charges nothing for it
status: open
opened: 2026-12-14
priority: P2
---


**The class.** When a rigid motion squares a line's direction
(`geom_core::UnitVec3::through_isometry` answering a length `k ≠ 1`),
`topo::transform` `map_isometry` stretches the line's parameter by `k`
and restates every stated chart image on it through
`geom_brep::Pcurve::stretched`. Each restatement rounds once:

- an `IsoLine`'s `rate / k`, and a linear `Harmonic` channel's `l / k`
  (`pcurve_cache.rs` `Pcurve::stretched`);
- a `General` net's knots, each `knot · k`
  (`geom` `NurbsCurve2::knots_scaled`, the same function's `General` arm).

The restated image therefore reads at `k·t` a point that differs from
the old image's at `t` by a few roundings of its own size. Nothing
charges that difference. `PcurveCache::stretched` carries the row's
certificate verbatim ("its certificate states distances, which the map
keeps"), `EdgeCurve::carried` carries the edge's, and a finished body's
move carries its verdict without asking tier 3 again (`finish.rs`
`moved_and_asked`), so the certificate's `max_residual` is the source
image's, not the restated one's.

**Size.** `k − 1` is a few `ε` (the squaring threshold is
`rounding_charge`, about `3.6e-15`), so the shift is of order `ε` times
the image's coordinates and the parameter, far inside any band. It is
uncharged, not large.

**What a fix decides.** Whether the map adds the restatement's rounding
to the carried certificate's residual (a charge of the form
`rounding_charge(|image| + |t|·|p'|)`), or states that a carried
certificate holds up to its own rounding and the at-rest band absorbs
it. Both restating sites should take the same answer.
