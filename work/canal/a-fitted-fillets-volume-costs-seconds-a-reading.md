---
id: a-fitted-fillets-volume-costs-seconds-a-reading
kind: issue
title: One reading of a fitted fillet band's volume takes 7 to 10 s at 1e-9 in release, and every finish of the body pays it
status: closed
opened: 2026-12-24
priority: P1
cost: M
parent: a-fillet-along-two-crossing-cylinders-refuses
branch: canal/band-measure
closed: 2026-12-28
pr: 10641
---


Measured on real bands (PR 10443, release, a 4-core cloud container): a
fillet between two crossing cylinders, 180 to 257 sections at ε 1e-9,
costs 38 ms a span and a round, so 7.3 to 9.7 s for round 0 alone. A
chamfer, which is polynomial, takes 0.3 s.

- About three quarters is the area, at its fixed 32 × 32 cells a span
  rectangle (O6, `crates/geom-brep/README.md`).
- The flux is no narrower for the band's many spans: 4.1e-10 m³ at 35
  points along and 3.8e-10 at 257. The width that is left comes from the
  one span across, and a round halves the cells both ways all the same.

The body rows of PR 10408 take 126 and 245 s for the same reason.

## Done when

A reading of the tee's band at 1e-9 costs well under a second in release,
its enclosures no wider than before, by a rule that spends its cells where
the width comes from. A row counts the work.

## Closed

PR 10641. Volume and area of a 1 mm fillet between cylinders of 10 and 6 mm at
1e-9: 12.5 s before, 0.61 s after (release, a 4-core cloud container). The
volume's enclosure is several thousand times narrower, and the area's about
ten. The cells are spent across the band, and `a_fitted_fillets_reading_is_a_few_a_span` in
`props/quad/ellipse/rows.rs` counts the readings. One kind of face reads wider
than before: a flat plate over weights that vary, 3.4e-7 against 4.2e-14.

What is left is in `work/quad/`: the polynomial fits' area
(`a-fitted-faces-volume-is-its-area-pass-at-seconds-a-reading`), and nets that
the new rule gives up on, up to 2.0 times slower than before
(`the-high-order-rule-is-given-up-at-the-price-of-one-grid-round`).
