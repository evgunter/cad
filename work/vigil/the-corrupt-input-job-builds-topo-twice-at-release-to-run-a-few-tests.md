---
id: the-corrupt-input-job-builds-topo-twice-at-release-to-run-a-few-tests
kind: issue
title: The corrupt input job builds topo twice at full release to run a few unit tests, a tenth of pull-request runner time
status: open
opened: 2026-12-23
priority: P2
cost: E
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
job needs it. `scripts/cut-self-dev-deps.py` leaves that edge here, since no pin
crate is in this job's scope to turn the testing features on.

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
