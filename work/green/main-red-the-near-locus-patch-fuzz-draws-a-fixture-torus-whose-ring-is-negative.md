---
id: main-red-the-near-locus-patch-fuzz-draws-a-fixture-torus-whose-ring-is-negative
kind: issue
title: main red: seeded sweeps draw a fixture radius or torus ring that the band cannot decide, and the fixture panics
status: open
opened: 2026-12-15
priority: P2
cost: E
---


Found by ONEROUND's `oneround/loop-stops` lane while counting its
suite against main.

`geom-brep` `patch_distance_sup_fuzz::near_locus_patches_of_every_kind_are_bounded`
fails at the default ε on main (`e31ee4e302`, release build) with
`CAD_FUZZ_SEED=0xbaa579781c36233b CAD_FUZZ_EFFORT=1`:

`a fixture torus's ring is not decided positive on the run's band:
Ok(Decided { sign: Negative, margin: MarginDiag(Value(-0.001980507177736679, …)) })`,
panicking in the fixture's own check (`crates/geom/src/surfaces/ring.rs`,
the tube and ring sign check, about line 292).

So the sweep's draw can hand a torus whose minor radius exceeds its
major. The draw, not the kernel, is wrong. It is seed-dependent, so a run
goes red about as often as it draws one. It is red on the unit's head
with the same seed, and the unit does not touch the draw.

## Two more draws of the same fixture (ε 1e-6)

The same panic, red on main (`e31ee4e302`, release) at
`CAD_TOLERANCE_EPS=1e-6` with these seeds, the ring read in band rather
than negative:

- `geom-brep` `curve_face::ellipse_torus::torus_rows::certified_torus_answers_hold_against_the_true_distance`,
  `CAD_FUZZ_SEED=0xdf3fdc72307d387b`: ring margin 6.6e-6 m, undecided
  against `(1e-6, 1e-5)`.
- `geom-brep` `pcurve_cache::circle_lane_rows::a_circles_projected_envelope_covers_its_residual`,
  `CAD_FUZZ_SEED=0x2f962856dba02e05`: ring margin 3.1e-6 m, undecided.

So the fixture's own check (`ring.rs`, positive on the run's band) and
the sweeps' draws disagree at the coarse band too: a draw of a thin ring
whose ring is within ten ε reads undecided there.

## From `main-red-eight-slow-rows-red-at-1e-6-on-main-c9cc651d9c` (2026-12-24)

Four fuzzers with the same defect at ε 1e-6: the draw is within the band of zero, and
the fixture door panics where the fuzzer should redraw.

- `geom-brep` `graze_rows::no_certified_miss_on_a_graze`: `Radius::fixture`, margin 5.7e-6.
- `topo` `section_cert_rows::every_torus_touch_holds_against_a_sampling_oracle`: `Radius::fixture`, margin 9.3e-6.
- `geom-brep` `circle_lane_rows::a_circles_projected_envelope_covers_its_residual`: `RingTorus::fixture`, margin 8.6e-6.
- `geom-brep` `ellipse_lane_rows::an_ellipses_projected_envelope_covers_its_residual`: `RingTorus::fixture`, margin 1.5e-6.

More seeds of the last two are below.

## Merged from `the-lane-fuzzers-draw-a-torus-whose-ring-is-inside-the-band` (2026-12-24, tracker clean-up)

**Why, for the two lane fuzzers.** `crates/geom-brep/src/pcurve_cache/circle_lane_rows.rs` and `ellipse_lane_rows.rs` both draw `ratio = 1 − log_uniform(1e-5, 0.5)` and `minor = scale · ratio`. So the ring's margin `major − minor` reaches down to `1e-5 · scale`, inside the 1e-6 run's band `(1e-6, 1e-5)` or under its zero. At ε 1e-9 and 1e-12 the same draws clear the band.

**Seeds, all at `CAD_TOLERANCE_EPS=1e-6`, `CAD_FUZZ_EFFORT=1`:**

- `pcurve_cache::ellipse_lane_rows::an_ellipses_projected_envelope_covers_its_residual`: `0x62d0f5c9bd23b7e0`, `0xb6ea0451dbcf2835`, `0x5196e1eff0950dc6` (`Indeterminate` at `1.96e-6`). `0x998ee7a9a8f78a21` is red here too.
- `pcurve_cache::circle_lane_rows::a_circles_projected_envelope_covers_its_residual`: `0x998ee7a9a8f78a21` (decided Zero at `6.586e-7`). `0x62d0f5c9bd23b7e0` and `0xb6ea0451dbcf2835` are red here too.
- `curve_face::circle_torus::in_band_sweep::a_circle_grazing_a_torus_is_answered_truly_or_not_at_all`: `0x4492baa7d98091a7` (decided Zero at `4.12e-7`).
- `curve_face::ellipse_torus::torus_rows::certified_torus_answers_hold_against_the_true_distance`: `0xed28d96c37e27b7c` (`Indeterminate` at `9.83e-6`).

The first three seeds were replayed on both sides of PR 8258's change to `Rng::log_uniform` and are red alike.

    CAD_TOLERANCE_EPS=1e-6 CAD_FUZZ_SEED=0x62d0f5c9bd23b7e0 CAD_FUZZ_EFFORT=1 \
      cargo nextest run -p geom-brep --lib --ignore-default-filter \
      -E 'test(=pcurve_cache::ellipse_lane_rows::an_ellipses_projected_envelope_covers_its_residual)'

**Done when** each draw keeps its ring and its radii past the run's band, as the cone branch of the same draws does with its cap (`1.01 · b.escalate()`), and every seed in this row passes.

## Merged from `an-ellipse-torus-fuzz-seed-draws-a-torus-whose-ring-convention-is-in-band` (2026-12-24, tracker clean-up)

More seeds of `curve_face::ellipse_torus::torus_rows::certified_torus_answers_hold_against_the_true_distance`, whose `millimetre` family draws `R − r` down to 4e-6:

- with `CAD_TOLERANCE_EPS=1e-6 CAD_FUZZ_EFFORT=1`: `0x3ea80f26c3a065f6` (margin 8.88e-6), `0x8f3af7fd0193fe1c`, `0x296907b8296cc745` (draw 75, `R − r` = 7.43e-6);
- found at the default ε or at 1e-12, in the row's own 1e-6 pass: `0x9fd7a6243bf09f33`, `0xb27e31258ec89b00`, `0xda3ffbd3eaed595f`, `0x31f1331db90e9f43`, `0xa00da6f2a06eefcb`, `0x18c721b4cca50dfa`, `0xe071b34d3cca0e69`, `0xb0caff8e574eeaa1`, `0x3a0790b1c3cbfab2`, `0x2721258bd8b3b6b0`, `0x12ef5c0007e519b4`, `0xf16f58a1203054fa`, `0x24d54ed8f5337e1f`.

These panicked in `circle_roots::door_answer` on a `ring_torus_convention` refusal. That refusal is gone since a ring is decided where a torus is made (`geom::RingTorus`), and `conic_oracle::torus` now panics at the mint instead, where the run's band does not read `R − r` positive. By reading, the seeds of the second list pass today at the default ε. None was replayed.
