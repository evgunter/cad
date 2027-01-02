---
id: the-division-of-a-bernstein-form-by-its-vanishing-end-is-written-twice
kind: issue
title: The division of a Bernstein form by the factor it vanishes with at an end is written twice
status: closed
opened: 2026-12-24
priority: P3
cost: E
closed: 2026-12-26
---

`Grid::over_side` (`crates/geom-core/src/spline/derivative.rs`) divides a
polynomial's Bernstein coefficients by the distance from an end it
vanishes at, one order at a time, on each line of a grid.
`Approach::parted` (`crates/geom-brep/src/contact.rs`) divides a contact
form by that distance's first or second power in one step, on its own
`Bern`. They are one identity,
`Bᵢⁿ(x) = C(n,i)/C(n−k,i−k)·xᵏ·Bᵢ₋ₖⁿ⁻ᵏ(x)`, and each first
takes the lower orders out: the first drops them, because the net proves
them zero, and the second subtracts them as a line, having conceded their
lean at the band.

Give the division one home in geom-core's Bernstein helpers, over a row
of coefficients at any scalar and any order, and read both from it. The
two spellings round differently (one division per order against one in
all), so a decision near the band can move by an ulp.

Closed by PR 10403, which took the second copy out with the reading that
divided by it (`Approach`). `Grid::over_side` is the one home left. A new
division on `Bern` in `crates/geom-brep/src/contact.rs` would make this
two again.
