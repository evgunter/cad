---
id: main-red-a-thin-lemons-lune-refuses-its-certificate-at-1e-12-on-the-ci-runner
kind: issue
title: Main red: a thin lemon's lune refuses its rung-3 certificate at 1e-12 on the CI runner, not locally
status: closed
opened: 2026-12-14
priority: P2
cost: M
closed: 2026-12-17
pr: 9519
branch: green/sweep-pins-1217
---


Found by BAND's line-contact lane on PR 8994's CI (heads `fde057dfc7` and `c4c9291acb`, job "test (kernel)", the ε = 1e-12 pass). The PR does not touch the revolve, the certificate or `crates/geom`.

**What.** `the_football_revolves::a_thin_lemons_lune_and_half_take_no_row` (`crates/sweep/tests/the_football_revolves.rs:857`) fails on the CI runner at `CAD_TOLERANCE_EPS=1e-12`: "the lune, R -0.99999, r 1: an Euler operation refused: edge … description does not certify: the analytic Intersection's rung-3 certificate refused — limb 2 (control-hull sup-norm bound) bounds the carrier's distance from the spindle by 1.35…".

**It does not reproduce locally.** At ε = 1e-12, it passes on a clean worktree of `origin/main` and on the PR head, both at `opt-level` 0 and at CI's `opt-level` 1. So it reads the runner, not the source: an input to limb 2's bound that differs between the CI runner and a local build. Two candidates are a thread-count- or CPU-feature-dependent path, or the per-crate opt-0 wrapper (`scripts/rustc-test-crates-opt0.sh`) the CI applies.

## Closed (2026-12-17, PR 9519)

The same test and payload as
`main-red-a-thin-lemons-lune-refuses-at-1e-12-after-poly-torus`,
closed into it: the row is pinned at 1e-12 on that payload, which also
reproduces on a hosted probe of main (run 49999283007), and the fix row
is CONIC's
`the-thin-lemons-lune-refuses-limb-2-on-its-spindle-edge-at-1e-12-since-poly-torus`.
