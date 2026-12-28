---
id: main-red-a-gap-of-twenty-zeros-reads-undecided-at-a-fuzz-seed
kind: issue
title: Main red (fuzz seed): torus_gap_near_tangent's twenty-zeros row reads a torus × cylinder pose 100 m out undecided at ε 1e-6
status: closed
opened: 2026-12-24
priority: P2
cost: E
closed: 2026-12-25
---


Filed by SECTCONE's tangent-ruling-clear lane (PR 10545), which met it on its CI.

## Measured

`crates/geom-brep/tests/torus_gap_near_tangent.rs` `a_gap_of_twenty_zeros_reads_transverse_for_each_partner` (~449) asserts that a pose whose true gap is twice the band's outer edge or more reads transverse (`Some(false)`). At seed `CAD_FUZZ_SEED=0x51934d1c1d5b3100 CAD_FUZZ_EFFORT=1`, pose 27 reads `None` instead (~468): a torus of ring `(3.8509, 0.3613)` and a cylinder of radius `0.3612`, kind 0, `100 m` out, tilt `4.43e-3`, at ε 1e-6, its true gap `2.04e-5`.

PR 10545's CI (run 51564480022, `test (kernel)`) met it. The seed replays red locally on a clean main worktree at `454f729091` (2026-12-24) as on the branch. The branch does not touch the torus arms or this row, so the red is main's.

## Done when

The row is green at that seed, or the row's sampling avoids the pose class with a stated reason. Either way, the seed replays green.

## Closed (2026-12-25): a duplicate of SECTTORUS's row

Closed into `secttorus/a-gap-of-twenty-zeros-on-a-thin-torus-reads-undecided-at-1e-6`, raised to P2 with the measurements: this seed is one of three recorded in one class, and a fresh run meets it about once in 3,000 (GREEN, lane A, PR 11187).
