---
id: the-composite-arms-binomial-overflows-on-a-high-degree-carrier
kind: issue
title: The composite arm's binomial overflows usize on a high-degree carrier, a panic in dev and wrapped weights in release
status: closed
opened: 2026-11-23
priority: P1
cost: E
closed: 2026-12-20
---


Found by the measurement lane of `work/scalar/a-crossing-parameters-check-bounds-across-the-face-and-its-readers-decide-along-the-edge.md`, 2026-11-23, while sweeping carrier degrees.

## What

`binomial` in `crates/geom-brep/src/curve_face/composite.rs` (about line 546) folds `acc * (n - i) / (i + 1)` in `usize`, and its doc says it is "exact for the degrees a carrier reaches". `product` calls it with the summed degree of two Bernstein rows, and multiplies two of its results before dividing (`binomial(p, i) * binomial(q, k - i)`), and `slope_row` calls `product` on the composite's numerator and denominator rows.

**Demonstrated** (dev profile, `crossings` through its public door): a degree-9 non-rational Bézier segment against a torus of major radius 10 and minor radius 1 panics with `attempt to multiply with overflow` at `binomial`, the backtrace through `product`. The composite against a torus has four times the carrier's degree, so the slope row's product is over degrees 35 and 36. A degree-7 carrier against the same torus runs.

**By inspection**: `[profile.release]` in the workspace `Cargo.toml` leaves `overflow-checks` off and says so, so the release build wraps instead. The weights `product` forms are then wrong numbers in point enclosures, the slope row built from them encloses nothing in particular, and `one_signed(slope_row(..))` is the reading the walk takes a piece as monotone on. A piece read monotone that is not is settled by its ends alone. Not run in release.

**Estimate, not verified**: the fold overflows once `C(n, i)·(n − i)` passes `2⁶⁴`, near `n = 62`; the summed degree in `slope_row` is twice the composite's less one, so the composite's degree at about 32: a torus from carrier degree 8, a cylinder, sphere or cone from 16, a plane from 32.

## What it asks

A binomial that cannot wrap on any degree the carrier's door admits (an exact wider integer, or the weights formed in certification arithmetic by the recurrence), or a typed refusal above the degree it is exact to. A row at the degree that overflows today.

The reproduction is not committed as a test: it is red in dev and silently passes in release. The carrier is `segment(9, ..)` of `crates/geom-brep/src/curve_face/composite/crossing_parameter_rows.rs` against that file's torus frame with radii 10 and 1.

## Closed

Cured by commit 59d7f3754b (2026-11-26), which gave the composite's rows one home: its products are `geom_core::spline::derivative::row_product`, whose binomials (`geom_core::spline::pieces::binomial`) fold in `u128` and are exact to `BINOMIAL_EXACT_MAX` = 56, and the walk (`composite/walk.rs`, the piece rows' degree filter) refuses a composite whose slope row passes `QUOTIENT_MAX_DEGREE` with `CompositeRefusal::Unread("the composite's degree passes the exact binomials' degree")` before any product is formed. The arm's own `usize` binomial is gone.

Re-run 2026-12-20 through `curve_face::cross`, dev and release alike: against the 10 m by 1 m torus the straight segment of degree 7 is crossed inside; degrees 8, 9, 14, 15, 20, 32, 40, 64 and 100 are each refused with that reason, as `MeetFault::Unsupported`. No panic, no wrapped weight. Carrier degree 8 is now refused where it was estimated to overflow.

Held by `curve_face::composite::crossing_parameter_rows::past_the_exact_binomials_the_composite_arm_refuses_typed` (degree 7 answered, degrees 8, 9 and 40 refused for the binomials' degree). Loosening the walk's filter by eight degrees turns it red at degree 8 (a touch refusal in place of the binomials' reason).

The sweep that went with this closure filed `work/splice/the-line-patch-arms-binomial-weights-pass-2-53-on-a-high-degree-patch.md`, `work/quad/a-rational-rims-power-form-reads-binomials-past-the-exact-degree.md` and `work/nurbs/the-binomial-folds-u128-overflows-past-degree-125.md`.

## Since

2026-12-24, PR 10431: the products take enclosed binomials past degree 56,
so the arm no longer refuses there, and the row that held the refusal is
`the_composite_arm_answers_at_every_carrier_degree` (degrees 7, 8, 9 and 20
against the same torus). The `f64` rows' rounding is measured to carrier
degree 60
(`the_term_magnitude_bounds_the_f64_rows_rounding_through_degree_60`); past
it, see `the-composite-arms-slope-lever-admits-sixteen-units-at-any-degree`.
