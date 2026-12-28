---
id: upper-bound-tests-across-the-crates-fold-their-worst-through-f64-max
kind: issue
title: Upper-bound tests in eight more crates and a shared speed sampler fold their worst error through f64::max, so a NaN answer passes
status: open
opened: 2026-12-25
priority: P3
cost: M
---


## Finding

`worst-case-folds-drop-a-nan-before-an-upper-bound-in-six-geom-core-tests`
is the finding, for `geom-core`. The same shape stands in the crates below:
the worst error starts at `0.0`, is folded with the inherent `f64::max`,
which drops a NaN operand, and is then asserted only from above. A sample
where the operation under test answers NaN is not counted against it.

The heaviest are the rows that hold a **certified bound** to dense samples.
A NaN sample is a point the bound was not held to, and the row does not say
so:

- `crates/step-import/src/recognize_curve.rs:1429`, `:1771` and `:2172`: the
  certified residual against the true deviation. The first two also assert a
  floor on `worst` where `delta > 0` (`:1771` everywhere), which stops an
  all-NaN run but not a partial one.
- `crates/sweep/tests/offb_r1_loft_probes.rs:77` and
  `crates/geom-brep/tests/approx_surface.rs:256`: the offset fit's `hull_sup`.
- `crates/geom/tests/curves/review_m5_pr4_adversarial.rs:113`: the curve
  fit's bound.
- `crates/mesh/src/chords.rs:2427` and `:2557`: the chord schedule's secant
  deviation.
- `crates/geom-brep/src/curve_pair/stand_rows.rs:565`: an edge's stand.

`crates/test-utils/src/rates.rs:22-23` is the same fold in a shared helper:
`sampled` answers the largest difference quotient per axis and drops a NaN
one, so its callers (`crates/geom-brep/src/pcurve_cache/speed_rows.rs`,
`crates/geom-brep/src/pcurve_cache/speed_net_search.rs`,
`crates/mesh/tests/reach_probes.rs`) hold a speed bound to the samples that
are numbers. One edit there covers all of them.

The rest assert that an operation lands within a rounding floor:

- `crates/editor-core`: `src/mate/turn.rs:255`,
  `tests/asm_r2a_mate_solve.rs:1287`,
  `tests/intent_dprime2_mates_read_geometry.rs:146`,
  `tests/p2_gauges.rs:508`.
- `crates/geom`: `src/curves.rs:3437` and `:3440`,
  `tests/curves/curvo_oracle.rs:58`.
- `crates/geom-brep`: `src/contact.rs:6565`,
  `src/curve_pair/pose/window.rs:1108`, `tests/interior_iso_review.rs:173`.
- `crates/mesh`: `src/sizing.rs:995` and `:1531`.
- `crates/sweep`: `src/blend/open/planar.rs:2429`,
  `tests/spiric_rim.rs:103-104`, `tests/the_football_revolves.rs:994`.
- `crates/topo`: `src/shell.rs:6259`,
  `tests/rigid_map_near_eps_approx.rs:251`,
  `tests/rim_dim_review_probes.rs:175`.
- `crates/viewer`: `tests/bundle_editor.rs:287`,
  `tests/review_bundle_r1.rs:186`.

## What closing it takes

Fold with a maximum that keeps NaN, so that `worst <= bound` is false.
`nan-keeping-max-is-spelled-in-five-places` is where that fold gets one
spelling. `rates.rs` first.

## Not verified

Read, not run, and no planted NaN was tried. That any of these operations
answers NaN today is not claimed: the gap is that the row would not say.
Each site's fold and assertion were read, in a window of about 18 lines, so
an earlier check elsewhere in a test that stops a NaN could have been missed.

The list is from a script that matched `x = x.max(` or
`let x = ….fold(0.0, f64::max);` against `assert!(x <= …)` inside one
`#[test]` with no `is_finite`, `is_nan` or `is_certified` in its body. It
does not see a fold in a helper (`rates.rs` was found by hand), a tuple of
worsts, or a minimum asserted from below. It gave 76 sites outside
`geom-core`; those not listed here were left out because the folded value
cannot be NaN, because the error is the test's own arithmetic, or because
they were not read.
