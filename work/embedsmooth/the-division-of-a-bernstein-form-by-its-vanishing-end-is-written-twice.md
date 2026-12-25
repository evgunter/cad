---
id: the-division-of-a-bernstein-form-by-its-vanishing-end-is-written-twice
kind: issue
title: The division of a Bernstein form by the factor it vanishes with at an end is written twice
status: parked
opened: 2026-12-24
priority: P3
cost: E
blocked_on: [a-closing-creases-end-read-concedes-an-in-band-stretch-longer-than-eps]
---

`Grid::over_side` (`crates/geom-core/src/spline/derivative.rs`) divides a
polynomial's Bernstein coefficients by the distance from an end it
vanishes at, one order at a time, on each line of a grid.
`end_read_factor` (`crates/geom-brep/src/contact.rs`) divides a contact
form by that distance's first or second power in one step, on its own
`Bern`. They are one identity,
`Bᵢⁿ(x) = C(n,i)/C(n−k,i−k)·xᵏ·Bᵢ₋ₖⁿ⁻ᵏ(x)`, and each drops the
coefficients it takes to be zero: the first because the net proves them
so, the second because it has conceded them at the band.

Give the division one home in geom-core's Bernstein helpers, over a row
of coefficients at any scalar and any order, and read both from it. The
two spellings round differently (one division per order against one in
all), so a decision near the band can move by an ulp.

It waits on `a-closing-creases-end-read-concedes-an-in-band-stretch-longer-than-eps`,
which is rewriting `end_read_factor`.
