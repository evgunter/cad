---
id: a-chart-images-rate-and-enclosure-are-each-spelled-twice-in-geom-brep-and-in-the-injectivity-certificate
kind: issue
title: A chart image's speed is spelled beside its rate in geom_brep (speed.rs beside rate.rs), and speed_bound refuses a rational general row that rate_box reads
status: dispatched
branch: embedchart/speed-rate-one-spelling
opened: 2026-11-24
priority: P1
cost: M
---

## Finding

A stored chart image's derivative has two spellings in `geom_brep`,
and one reader outside it:

1. **`speed.rs` beside `rate.rs`.** `Pcurve::speed_bound`
   (`pcurve_cache/speed.rs`) derives each form's speed, an unsigned sup
   over the span, form by form; `Pcurve::rate_box`
   (`pcurve_cache/rate.rs`) derives the same derivative as a signed box
   over a piece. Neither reads the other. In particular `rate.rs`'s
   `iso_arc_rate_box` re-derives `speed::iso_arc_rate`'s bounds on `g′`
   (`1/(4m·tan(h/4))/λ` and `λ/(2m·sin(h/2))`) in its own words.
2. **`speed_bound` refuses `RationalGeneral` where `rate_box` reads it.**
   `speed::general_speeds` refuses a general image with varying weights
   (`NoSpeedBound::RationalGeneral`); `rate.rs`'s `net2_rate_box` reads
   the same image by the quotient rule on each stretch's homogeneous
   controls. One door bounds a quantity the other says has no bound.
3. **`chord_join.rs`'s `v_var`** spells a harmonic image's speed,
   `√(pa² + pb²) + |pl|`, beside both: filed under HONEJOIN as
   `work/honejoin/chord-join-spells-a-harmonic-images-speed-bound-beside-geom-brep.md`.

**Band P1**, by `work/README.md`'s definition: two implementations of
one underlying logic.

## What a fix needs

`speed_bound` read as `rate_box`'s magnitude over the span (the larger
of each axis's two ends' absolute values), so the rate is the one
spelling and `iso_arc_rate` goes. That moves `speed_bound`'s values,
which size the mesher's chord counts, so the move is its own unit: its
measure is the mesher's, not the certificate's, and its rows are the
speed rows and the mesh budget.

## History

Filed 2026-11-24 from `embed/cone-image`'s dual review with three
items, all in the injectivity certificate: `Focal::rate` beside
`speed.rs`, `Harmonic::on` beside `harmonic_span_box`, and `Wall::on`.
Claimed by EMBEDCHART on 2026-12-02 into the unit
`embedchart/chart-image`, which removed the certificate's own spelling
of every chart image: its value and rate read `Pcurve::chart_box` and
`Pcurve::rate_box`, the new rate door. That closed the certificate's
half. On 2026-12-03 the row was rewritten to the residue above, which
lies in `geom_brep` and in `chord_join.rs`, and released to stand
alone.
