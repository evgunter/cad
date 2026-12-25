---
id: main-red-a-gap-of-twenty-zeros-reads-undecided-at-a-fuzz-seed
kind: issue
title: Main red (fuzz seed): torus_gap_near_tangent's twenty-zeros row reads a torus × cylinder pose 100 m out undecided at ε 1e-6
status: open
opened: 2026-12-24
priority: P2
cost: E
---


Filed by SECTCONE's tangent-ruling-clear lane (PR 10545), which met it on its CI.

## Measured

`crates/geom-brep/tests/torus_gap_near_tangent.rs` `a_gap_of_twenty_zeros_reads_transverse_for_each_partner` (~449) asserts that a pose whose true gap is twice the band's outer edge or more reads transverse (`Some(false)`). At seed `CAD_FUZZ_SEED=0x51934d1c1d5b3100 CAD_FUZZ_EFFORT=1`, pose 27 reads `None` instead (~468): a torus of ring `(3.8509, 0.3613)` and a cylinder of radius `0.3612`, kind 0, `100 m` out, tilt `4.43e-3`, at ε 1e-6, its true gap `2.04e-5`.

PR 10545's CI (run 51564480022, `test (kernel)`) met it. The seed replays red locally on a clean main worktree at `454f729091` (2026-12-24) as on the branch. The branch does not touch the torus arms or this row, so the red is main's.

## Done when

The row is green at that seed, or the row's sampling avoids the pose class with a stated reason. Either way, the seed replays green.

2026-12-25: a torus and a cone read undecided too, at ε 1e-6 in the row, on the
seed `0x9f6a0e069eb1232d` at effort 1 (pose 20, kind 2, 0 m out), on main
`0c655141f8` and on PR 10814's `673b9dbd67`. So it is not the cylinder's alone.
