---
id: the-screw-round-trip-tests-cost-up-to-27-minutes-each-in-the-dev-profile
kind: issue
title: The five screw round-trip tests take 1 to 27 minutes each, alone, in the dev profile
status: open
opened: 2026-12-27
priority: P3
cost: M
---


`crates/step-import/tests/a_screw_round_trips.rs` came with PR 11786. All five
tests are in the slow set of `.config/nextest.toml`, whose figures are of a
build at opt 1. Each alone, dev profile (opt 0), ε 1e-9, a 4-core box, seconds:

| test | here | the slow set's, opt 1 |
|---|---|---|
| `a_rod_of_one_turn_comes_back` | 72 | 16 |
| `a_spring_of_two_turns_comes_back` | 445 | 100 |
| `a_rod_comes_back_at_whole_turns_and_beside_them` | 792 | 194 |
| `a_spring_of_eight_turns_comes_back` | 1405 | 295 |
| `a_rod_of_twenty_turns_comes_back` | 1612 | 336 |

The last three were timed with little else running, and not with nothing. A test
runs on two or more threads (the spring of two turns: 983 s of CPU in 445 s), so
several at once cost each other more. Whoever runs the whole `step-import` suite
without the slow set's filter in the dev profile pays over an hour for these
five. At `--release` they pass at 1e-9, 1e-6 and 1.37e-12, all five in 9 to 15
minutes beside other tests.

## Where the time goes

32 stacks, about 2 s apart, of the rod of one turn:

- 14 in the test's own `read`, which measures the volume of the body before and
  after;
- 14 in the import's inside-out check, `topo::validate::plus_v_by_sign`. That one
  is QUAD's
  [`a-spline-walls-import-at-the-least-eps-waits-on-its-area`](../quad/a-spline-walls-import-at-the-least-eps-waits-on-its-area.md);
- 4 in the rest of the import.

**A coarser reading in the test does not plainly cure it.** With `read` asked at
1e-5 m in place of 1e-6 m the rod of one turn ends at the same pads, and in 64 s
against 74 s, one run each. The spring of two turns takes 309 s in place of 445 s,
but its volume is then held to 5.3e-10 of 6.28e-8 m³, 0.8%. The test was left as
it is.

## What would close it

QUAD's row takes the inside-out check. For the test, either a volume reading
that is cheap at these widths, or a choice of how closely a returned screw's
volume is to be held. Without either, a word in the test's module doc to run it
in an optimized build.
