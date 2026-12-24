---
id: the-corrupt-input-job-builds-topo-twice-at-release-to-run-a-few-tests
kind: issue
title: The corrupt input job builds topo twice at full release to run a few unit tests, a tenth of pull-request runner time
status: closed
opened: 2026-12-23
priority: P2
cost: E
branch: vigil/corrupt-input-opt0
closed: 2026-12-23
pr: 10182
---

`ci.yml`'s `corrupt input (release profile)` job runs `cargo test --release -p
topo --lib` over three test modules with debug assertions off, on every diff
that seeds topo. It took 12.7 minutes at the median (p90 15.7; 352 jobs,
2026-12-19 to 12-23), nearly all of it building, and 10% of all pull-request
runner minutes. It is the longest job of a run now and then (10 of 556).

## Where the time goes

Two release builds of topo: the library, then the unit-test harness, which is
the crate over again. The harness needs the library only because topo names
itself as a dev-dependency (`crates/topo/Cargo.toml`), and nothing else in the
job needs it
(`a-crates-unit-test-harness-waits-for-its-own-library`).

## Levers, not measured

- Drop the edge and pass `--features topo/sweep-testing,topo/test-support`: the
  library is then never built.
- `opt-level = 1` and link-time passes off, as the tour's `ci-tour` profile has.
  What the job asks is what the code does with its debug assertions compiled
  out, and the nightly runs the same tests at the full release profile. This
  one changes the profile a pull request is tested at, so say so when taking it.

Replayed at half the time, on top of the cuts in
`a-pr-gate-runs-twenty-minutes-before-any-queue`: 0.5 minutes off the median
run and 4% off the runner minutes.

## Measured, and taken (2026-12-23)

The job's own command on one 4-core box, one build at a time, externals
already built, the same 49 tests passing in each (main `ad35679ae4`):

| build | building | tests | together |
|---|---|---|---|
| as it was (opt 3) | 981 s | 10 s | 991 s |
| opt 1 | 651 s | 14 s | 665 s |
| **opt 0** | 271 s | 46 s | **317 s** |
| opt 0 for topo, 1 for the rest | 256 s | 34 s | 290 s |
| opt 0, and topo's dev-dependency on itself cut | 185 s | 40 s | 225 s |

Opt 0 is taken: one setting on the job's step. The tests ask what the
kernel does with its `debug_assert`s compiled out, which is a `cfg`. One of
them also times a torn walk against 10 ms: at opt 0 it reads 0.07 to 0.3 ms
in most of 29 runs and 1.25 ms at the worst. Opt 0 for topo alone saves 27
seconds more and needs a setting for one package, so it was left.
`nightly.yml`'s `topo-release` job runs the same
rows at the full release profile.

The next 90 seconds are the library that the harness waits for and does not
use. Taking them means editing a manifest in the runner's checkout, so that
stays with `a-crates-unit-test-harness-waits-for-its-own-library`.

## Closed (PR 10182)

Hosted (run 51422244657, the new cache key still empty): the job took 3.8
minutes, 2.9 of them building, against 13.8 at the median over 29 jobs since
10:00Z that day. 49 tests passed.

The PR edits `large_torn_body_terminates_quickly`, which cost 0.51 s in the
fast set, over the 0.25 s an edited row may cost. Its struts now go up in one
surgery scope, so a debug build checks the whole body once and not 500 times:
0.10 s, the same body and the same assertion.
