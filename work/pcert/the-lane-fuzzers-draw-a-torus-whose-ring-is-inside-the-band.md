---
id: the-lane-fuzzers-draw-a-torus-whose-ring-is-inside-the-band
kind: issue
title: The circle and ellipse lane fuzzers draw a torus with major − minor inside the band at ε 1e-6, and its fixture refuses
status: open
opened: 2026-12-04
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
