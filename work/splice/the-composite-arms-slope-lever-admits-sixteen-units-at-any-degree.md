---
id: the-composite-arms-slope-lever-admits-sixteen-units-at-any-degree
kind: issue
title: The composite arm's slope lever admits sixteen units of rounding at any degree, and the rows' rounding grows with the degree
status: closed
opened: 2026-12-24
priority: P3
cost: E
closed: 2026-12-24
pr: 10431
---

Found by LATHE's `lathe/quotient-degree` (PR 10431), which let the arm answer
past the exact binomials' degree.

## What

`slope_lever` (`crates/geom-brep/src/curve_face/composite/walk.rs`) reads a
slope's sign where sixteen units of rounding of the rows' term magnitude stay
under it, on the premise that a coefficient of `PieceRows` stands "within a
few units of rounding" of the exact one. At `f64` the count grows with the
degree. **Measured** against exact rationals, a cylinder's numerator, the
farthest coefficient of the row in units of the term magnitude:

| carrier degree | 3 | 28 | 29 | 40 | 60 |
|---|---|---|---|---|---|
| units | 1.3 | 1.8 | 2.0 | 2.8 | 4.5 |

A torus's composite has twice the cylinder's degree and was not measured. At
this rate the sixteen are spent somewhere past carrier degree 200 on a
cylinder, and sooner on a torus. Before PR 10431 the arm refused past slope
degree 56, which hid it. At `Interval` the rows enclose, and the sign is a
proof at any degree.

No wrong sign has been seen; no carrier of such a degree has been.

## What it asks

The lever's count as a function of the composite's degree, or a typed refusal
at `f64` past the degree that sixteen units are shown to cover, with a row on
the torus.

## How it was closed

PR 10431's review measured the torus: at most 0.79 of the sixteen units at
carrier degree 100, the numerators' own coefficients 1.55 units off through
degree 29, 1.95 at 60 and 2.58 at 100. The slope row passes the range of an
`f64` past carrier degree 128, and a row that is not finite is refused there
(`PAST_THE_RANGE`), so the sixteen units cover every degree that the arm
answers at.
