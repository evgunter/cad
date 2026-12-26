---
id: the-volume-of-a-spline-wall-refuses-above-degree-eleven
kind: issue
title: The volume quadrature refuses a rational spline wall above degree 11, because its Bernstein products stop at the last binomial row an f64 holds exactly
status: closed
opened: 2026-12-24
priority: P1
cost: M
refs: [a-lofts-refined-arc-sub-walls-crease-between-their-sections, a-rational-rims-power-form-reads-binomials-past-the-exact-degree, a-ringed-spline-face-has-no-volume-lane]
closed: 2026-12-24
pr: 10431
---

Found by LATHE's loft probe (`lathe/loft-probe`, `dc965ef8fb`, never
merged). A loft's walls of degree 13 and 17 around the section, and one
with six arcs of really different angles, construct and then refuse at the
finish: `VolumeUncomputable / QuadratureUnsupported`, "5*max(p,q) above
QUOTIENT_MAX_DEGREE". Degree 11 finishes at the default ε.

## Why

`MeasureCells::build` (`crates/geom-brep/src/props/quad/cells.rs`) refuses
where `cell_measure_quotients` answers `None`. That bound reads the flux's
second partials over the fifth power of the weight, so its Bernstein
products have degree `5·max(p, q)`. `product`
(`crates/geom-core/src/spline/derivative.rs`) stops at
`QUOTIENT_MAX_DEGREE`, which is `BINOMIAL_EXACT_MAX = 56`
(`crates/geom-core/src/spline/pieces.rs`), the last row whose entries are
all exact `f64`s. Nothing about a wall of degree 13 is undefined: the stop
is the size of a table.

## The fix, by reading

**A reader refuses where its bound does not certify, and never at the size
of a table.** The certified lane runs in `Interval`, where a binomial that
no `f64` holds can enter as the interval that encloses it, and the result
still encloses the truth. Raising the constant alone would be unsound,
since a rounded point is not the binomial. At `f64` the same row is a
rounded value, as every other operation there is.

- `binomial()` is stated to row 125, which is a wall of degree 25.
- The constant also gates `patch_bound` and `mesh/chords.rs`, at three
  times the degree, and `compose.rs` answers `NaN` past row 56.
- One look is owed at whether the reader raises both directions to
  `max(p, q)` before it multiplies. A wall of degree 11 by 2 would then be
  read as 11 by 11, and part of its cost would be the reader's own.

In a model, the fifth power of random positive weights of degree 13, 21 and
25 kept a relative error under 1e-15 with rounded binomials. That is the
denominator alone. The numerator cancels, and has to be measured here.

## Done when

A rational wall of degree 13 and one of degree 21 finish with a volume that
holds a closed form at the default ε, at `f64` and `Interval`, and what the
mass reading costs at each degree is on the PR.

## Closed

PR 10431. The Bernstein products of `spline/derivative.rs` and
`spline/compose.rs` have no degree ceiling: a binomial that no `f64` holds
enters as the enclosure of its integer
(`geom_core::spline::pieces::binomial_at`), and a reading refuses where it
does not certify. `QUOTIENT_MAX_DEGREE` is gone, and with it the refusals of
`patch_bound`, `mesh/chords.rs` and the composite arm, and the integral area
floor's zero past degree 28.

The diagnosis held. The look it asked for: the reader does not raise both
directions to `max(p, q)`. Each numerator is raised to its weight power's own
bidegree, `(5p, 5q)`, so a wall of 11 by 2 is read as 11 by 2.

Held by `crates/topo/tests/a_spline_walls_volume_holds_at_every_degree.rs`
(the solid finished at `f64` and at `Interval`, walls of bidegree (13, 2) and
(21, 1)). What it costs at each degree is on the PR. What stops a wall
next is time: past about ten seconds of work the reader refuses, typed
(`a-rational-wall-past-ten-seconds-of-work-refuses-for-its-cost`).
