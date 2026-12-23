---
id: a-lifted-rows-shift-rounding-is-charged-by-no-reader
kind: issue
title: A lifted row's whole-period shift rounds at f64, and no reader charges it
status: open
opened: 2026-12-14
priority: P2
cost: M
refs: [a-stretched-lines-restated-image-rounds-uncharged]
---


Found by both designers of the admitted-fit map fork (`[ev]` PR 9223, rounds 4–5). Read by source; nothing was run.

**The rounding.** `topo::joint::Deck::apply` (`crates/topo/src/joint.rs:159`) moves a lifted row whole periods by `shift_along`, which calls `translate(period.times(k), …)` (`crates/geom-brep/src/pcurve_cache.rs`).
- `Period::times` is `T::integer(k) * length()`, and a knot domain's length is `hi − lo` (`crates/geom-core/src/period.rs`).
- At `f64` a net's moved control coordinate is `fl(c + fl(k·fl(hi − lo)))`. It is at most `u·(|c′| + 2|k|L)` from the exact value in the chart, with `u = 2⁻⁵³`; multiply by the wall's sup stretch for metres.
- A harmonic row's phase plus `kτ` rounds the same way. So does an iso row's held value, which `Period::moved` keeps exact only for `k = ±1` at a domain end.

**Nothing charges it.**
- The row's band was decided for the stored row, not the moved one.
- `spline_trim::bezier_pieces` enters each control point as `Tracked::exact` (`crates/topo/src/spline_trim.rs`, around :1393), so a moved net's rounding is never charged. This applies to `General` rows today.
- The iso arm of `image_pieces` does charge its ends (`rounding_charge`). The net arm does not.

**Size.**
- At `k = 1`, on a unit domain and a wall about 1 m across, it is about 1e-16 m.
- `k` is uncapped by design (DR-263). At `k ≈ 1e6` on a 10 m wall it is about 1e-9 m, past the band at ε 1e-12.

**What closes it.** One of:
- a reader that tracks rounding charges the move wherever the row's `lift` is not the identity; or
- the lift hands out the stored row behind accessors that move what they read in the reader's own tracked arithmetic.

Which one is the representation the admitted-fit arm unit (`an-admitted-fit-is-a-pcurve-arm-of-its-own`) rules at its spec, so this row is closed by that unit or beside it.

**2026-12-23 (PR 9245 landed).** The unit chose the second representation for a fit alone: the stored row beside its deck element, the translation summed at each read (`geom_brep::LiftedImage::Beside`). A stated net and a closed form are still moved as data. Neither sum's rounding is charged that I could find by reading, so this row stays open for all three. `bezier_pieces` has changed since this was written: it no longer enters its control points through `Tracked::exact`.
