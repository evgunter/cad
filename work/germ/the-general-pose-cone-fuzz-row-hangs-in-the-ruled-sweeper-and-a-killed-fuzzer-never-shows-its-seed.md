---
id: the-general-pose-cone-fuzz-row-hangs-in-the-ruled-sweeper-and-a-killed-fuzzer-never-shows-its-seed
kind: issue
title: topo: the_general_pose_cone_rows_agree_with_the_traced_section hung over 53 minutes in pair_section::ruling's Sweeper on one seed, and the seed is lost because a fuzzer killed mid-run never prints it
status: open
opened: 2026-12-01
---


Filed by the turn-lever lane (PR 7262), at the ONEROUND orchestrator's
request. The lane holds the only evidence. The unit touches neither file
below.

## What was seen

`topo`'s `boolean::section_cert::cone_pair_search::the_general_pose_cone_rows_agree_with_the_traced_section`
(`crates/topo/src/boolean/section_cert/cone_pair_search.rs:1223`) ran
**over 53 minutes** on one fresh seed: nextest reported it `SLOW
[>3180s]` before the run was killed.

- When: 2026-11-30, about 20:30–21:29Z.
- What ran: `cargo nextest run` at `CAD_TOLERANCE_EPS=1e-9`,
  `CAD_FUZZ_EFFORT` unset (the default), `CAD_FUZZ_SEED` unset.
- On: the turn-lever head of the time (`99e8e8292b`, with main
  `d6ba04d871` merged in).

Rerun afterwards on the same tree, by the test binary directly:
- the same row hung a second time, past 90 s, and was sampled;
- a third run passed in 27 s;
- main `d6ba04d871`'s own run passed it in 42 s.
So it is the seed, not the tree.

The sampled stacks (gdb, `thread apply all bt`, on the second run) all
sit in the ruled sweep of a cone pair, in
`geom_brep::pair_section::ruling::Sweeper<f64, RuledCone<f64>>`:

```
Sweeper::clearance          (crates/geom-brep/src/pair_section/ruling.rs:2648)
Sweeper::winds_about        (ruling.rs:2597)
Sweeper::read_windings      (ruling.rs:2573), from arc_components' closure
Sweeper::arc_components     (ruling.rs:2207)
Sweeper::run
sweep_about::<f64, RuledCone<f64>>  (ruling.rs:1642)
cone_ruled
```

So the hang is a winding read that does not end, or does not end soon,
on one general-pose cone pair.

## Why there is no seed, and why that is a class

`test_utils::fuzz::start` (`crates/test-utils/src/fuzz.rs:239`) prints
the seed with `println!` (line 241). The test harness captures a test's
stdout and shows it only when the test ends: both nextest and libtest do
this, unless run with `--no-capture`. Both hung runs were killed before
the test ended, so the seed was never shown. Neither the nextest log nor
the direct run's log (`running for over 60 seconds`, then nothing) holds
it.

So any fuzz row that hangs under a capturing runner loses its seed. The
hang is the one failure a fuzzer cannot report, which makes it a class,
not this test. Ways out:
- print the seed to stderr unbuffered, or to a file, at `start`;
- or give fuzz rows a per-case time limit that panics with the seed.

## Repair shape

Two rows' worth:
- make a fuzzer's seed survive a kill (above);
- then hunt the general-pose cone row over fresh seeds with a per-test
  time limit until one hangs, pin it, and find which winding read in
  `Sweeper::winds_about` fails to end.

## A seed that hangs

`CAD_FUZZ_SEED=0xfe4451d67356d57b`, at `CAD_FUZZ_EFFORT` unset, on `6d2af7b65c0` (ONEROUND's family E, which changes neither `pair_section::ruling` nor `pair_section::cones` nor this test). Found 2026-12-27: nextest prints a killed test's captured output at the end of a run that is stopped by a signal, so a `SIGTERM` to nextest shows the seed that killing the test does not.

- One run was stopped at 2381 s, and two replays at 560 s. All three finish "oblique cylinder", "cylinder near the apex" and "cylinder near a tangency", and print no later arm: the pose that does not end is in "cylinder near the aperture".
- The stack, sampled at 70 s, is the one above: `Sweeper::piece_box` from `winds_about`, `read_windings`, `run`, `cone_ruled`.

```
CAD_FUZZ_SEED=0xfe4451d67356d57b cargo test -p topo --lib --all-features -- --exact --nocapture \
  boolean::section_cert::cone_pair_search::the_general_pose_cone_rows_agree_with_the_traced_section
```
