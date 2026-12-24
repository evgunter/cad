---
id: the-lane-fuzzers-draw-a-torus-whose-ring-is-inside-the-band
kind: issue
title: The circle and ellipse lane fuzzers draw a torus with major − minor inside the band at ε 1e-6, and its fixture refuses
status: closed
opened: 2026-12-04
closed: 2026-12-24
priority: P3
cost: C
---


Found by ONEHOME while triaging PR 7609 at ε 1e-6 (2026-12-04). The red is the same with and without that PR's change, so it is main's. It is a fuzz draw, not a kernel defect: the fixture refuses before any certificate is asked.

## What fails

At `CAD_TOLERANCE_EPS=1e-6`:
- `pcurve_cache::ellipse_lane_rows::an_ellipses_projected_envelope_covers_its_residual` panics at seeds `0x62d0f5c9bd23b7e0` and `0xb6ea0451dbcf2835`.
- `pcurve_cache::circle_lane_rows::a_circles_projected_envelope_covers_its_residual` panics at seed `0x998ee7a9a8f78a21`.

Each panics inside `geom::RingTorus::fixture` (`crates/geom/src/surfaces/ring.rs:292`):

    a fixture torus's ring is not decided positive on the run's band:
      Err(Indeterminate { margin: Value(8.723e-6), band: (1e-6, 1e-5) })     # ellipse, 0x62d0…
      Ok(Decided { sign: Zero, margin: Value(6.586e-7) })                    # circle, 0x998e…

## Why

The draws reach the torus case through:
- `crates/geom-brep/src/pcurve_cache/ellipse_lane_rows.rs:590-597`;
- `crates/geom-brep/src/pcurve_cache/circle_lane_rows.rs:1143-1151`.

Both take `ratio = 1 − log_uniform(1e-5, 0.5)` and `minor = scale · ratio`. So the ring's margin `major − minor = scale · log_uniform(1e-5, 0.5)` reaches down to `1e-5 · scale`. That is inside the 1e-6 run's band `(1e-6, 1e-5)`, or under its zero, for a scale near 1 or smaller. The fixture rightly refuses to state such a torus. At ε 1e-9 and 1e-12 the same draws clear the band.

## Reproduce

    CAD_TOLERANCE_EPS=1e-6 CAD_FUZZ_SEED=0x62d0f5c9bd23b7e0 CAD_FUZZ_EFFORT=1 \
      cargo nextest run -p geom-brep --lib --ignore-default-filter \
      -E 'test(=pcurve_cache::ellipse_lane_rows::an_ellipses_projected_envelope_covers_its_residual)'

## Done when

The torus branch of both draws keeps `major − minor` past the run's band, for example by flooring the log-uniform at `b.escalate() / scale` the way the cone branch's `minor` floors at `1.01 · b.escalate()`. The three seeds above then pass at ε 1e-6.


## The fuzz draw changed under this row's seeds (2026-12-05)

From ONEROUND's system-libm unit (PR 8258). `test_utils::fuzz::Rng::log_uniform`
reads `libm::pow(10, range(libm::log10(lo), libm::log10(hi)))` from that PR
on, where it read std's `powf`/`log10` (the system libm); about one draw in
ten changes in its last bit, so a recorded seed can draw another input than
it did. Each seed this row records was replayed with the row's test on main
at `f7619cccd` (before) and on PR 8258's fix head (after), at the default ε,
1e-6 and 1e-12 (a test that sets its own band reads it at every row), on
glibc 2.39; red/green before → after, and whether the output is the same:

- `an_ellipses_projected_envelope_covers_its_residual`, `CAD_FUZZ_SEED=0x62d0f5c9bd23b7e0` (effort 1): default: green → green, 1e-6: red → red, 1e-12: green → green.
- `an_ellipses_projected_envelope_covers_its_residual`, `CAD_FUZZ_SEED=0xb6ea0451dbcf2835` (effort 1): default: green → green, 1e-6: red → red, 1e-12: green → green.
- `an_ellipses_projected_envelope_covers_its_residual`, `CAD_FUZZ_SEED=0x998ee7a9a8f78a21` (effort 1): default: green → green, 1e-6: red → red, 1e-12: green → green.
- `a_circles_projected_envelope_covers_its_residual`, `CAD_FUZZ_SEED=0x62d0f5c9bd23b7e0` (effort 1): default: green → green, 1e-6: red → red, 1e-12: green → green.
- `a_circles_projected_envelope_covers_its_residual`, `CAD_FUZZ_SEED=0xb6ea0451dbcf2835` (effort 1): default: green → green, 1e-6: red → red, 1e-12: green → green.
- `a_circles_projected_envelope_covers_its_residual`, `CAD_FUZZ_SEED=0x998ee7a9a8f78a21` (effort 1): default: green → green, 1e-6: red → red, 1e-12: green → green.

No seed of this row draws a different input that is red: every red above has the same text on both sides, so its recorded input stands as written.

**2026-12-14 (PR 9159 triage), two more seeds at ε 1e-6**, red alike on
`conic/polynomial` plus main:
- `curve_face::circle_torus::in_band_sweep::a_circle_grazing_a_torus_is_answered_truly_or_not_at_all`,
  `CAD_FUZZ_SEED=0x4492baa7d98091a7`, decided Zero at `4.12e-7`;
- `pcurve_cache::ellipse_lane_rows::an_ellipses_projected_envelope_covers_its_residual`,
  `CAD_FUZZ_SEED=0x5196e1eff0950dc6`, `Indeterminate` at `1.96e-6`.

**2026-12-23 (SCALAR's PR 10086), one more seed at ε 1e-6**, red alike on
main at `b5a964706`:
`curve_face::ellipse_torus::torus_rows::certified_torus_answers_hold_against_the_true_distance`,
`CAD_FUZZ_SEED=0xed28d96c37e27b7c`, `Indeterminate` at `9.83e-6`.

## Clean-up (2026-12-24)

Still so: `circle_lane_rows.rs` and `ellipse_lane_rows.rs` both draw
`1 − log_uniform(1e-5, 0.5)`. The cone arm of the same draw was fixed by a
cap at the draw, which is the shape to copy.

## Closed (2026-12-24, tracker clean-up): merged into `main-red-the-near-locus-patch-fuzz-draws-a-fixture-torus-whose-ring-is-negative`

One defect and one fix: a sweep draws a torus ring or a radius that the run's band cannot decide, and the fixture door panics. That row holds the draws from every sweep, and every seed here is carried there.
