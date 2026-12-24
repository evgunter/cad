---
id: a-fitted-fillets-volume-costs-seconds-a-reading
kind: issue
title: One reading of a fitted fillet band's volume takes 7 to 10 s at 1e-9 in release, and every finish of the body pays it
status: dispatched
opened: 2026-12-24
priority: P1
cost: M
parent: a-fillet-along-two-crossing-cylinders-refuses
blocked_on: [a-fitted-faces-volume-takes-minutes]
branch: canal/band-measure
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
