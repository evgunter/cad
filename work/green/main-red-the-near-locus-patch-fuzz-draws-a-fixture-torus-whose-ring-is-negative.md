---
id: main-red-the-near-locus-patch-fuzz-draws-a-fixture-torus-whose-ring-is-negative
kind: issue
title: "main red: three seeded sweeps draw a fixture torus whose ring (major − minor) is not decided positive, and the fixture panics"
status: open
opened: 2026-12-15
priority: P2
cost: C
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
