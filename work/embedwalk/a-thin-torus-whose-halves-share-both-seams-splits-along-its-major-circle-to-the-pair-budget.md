---
id: a-thin-torus-whose-halves-share-both-seams-splits-along-its-major-circle-to-the-pair-budget
kind: issue
title: A thin torus whose two half-tube faces share both latitude seams is split along its major circle until the pair budget runs out: the cavity of minor radius 1e-6 refuses Budget(Pairs)
status: open
opened: 2026-12-06
priority: P1
---


## Finding

Measured 2026-12-06 for EMBEDGATE (lane f64-cavity, on main
`136648b158`) with the shell's cavity gate asked at f64
(`the-f64-cavity-gate-refuses-thirty-two-valid-shells`, local and
uncommitted; dev profile, topo at opt 0).

`shell7_r2_probes::p2_the_torus_at_a_thickness_approaching_its_minor_radius`
(`crates/sweep/tests/shell7_r2_probes.rs`) shells `tube_torus(2.0,
0.5)` at `t = 0.499_999`. On main it shells to its closed form; asked,
the cavity (a torus of minor radius 1e-6, two half-tube faces `3v1`
and `4v1` sharing both latitude seams) refuses
`Budget(Pairs { max_cell_pairs: 65536 })` on `3v1 × 4v1`, receipt
27,300 discharged / 65,533 splits / 38,235 abandoned, 0 certified,
after about 80 s. The test passes anyway: it prints a refusal and
asserts only on a shelled body, so the refusal shows in no red test.
At `t = 0.4` and `0.49` the cavity is `Embedded` at 3,062 and 24,566
discharged.

**Where it stops**: the last pair is at depth 26, `u ∈ (5.23854,
5.23931)` on both faces, `v ∈ (-π, 5.2e-10)` against `v ∈ (-5.2e-10,
π)`: each cell is still its face's whole half tube, sharing both seams.
The metric split halves the longer axis, and along the major circle
(about 12.6 m) every cell is longer than its half circumference (about
3.1e-6 m) until `u` is cut to about 2^-22 of a turn, so the walk spends
the budget cutting slices of the tube and never splits across it. No
pair certifies (0 in the receipt); whether a slice pair sharing two
edges is ever offered to `departure` (whose self-pair form takes
exactly one shared edge, `injective::certify_self`) is not traced.

Blocks the f64 cavity gate (a valid body the switch refuses), though
no test reds on it.
