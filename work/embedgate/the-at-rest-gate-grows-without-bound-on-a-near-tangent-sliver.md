---
id: the-at-rest-gate-grows-without-bound-on-a-near-tangent-sliver
kind: issue
title: The at-rest gate's memory grows without bound on a turned near-tangent sliver (about 1.3 GB a minute), where it should refuse as Budget
status: open
opened: 2026-12-16
priority: P1
cost: M
---

## Finding

`sweep::all a_rigid_turn_keeps_a_slivers_volume::a_turned_sliver_validates_and_measures_its_own_volume` (`crates/sweep/tests/a_rigid_turn_keeps_a_slivers_volume.rs:64`) runs its process out of memory on `embedgate/gate`. It splits a unit cylinder by eight near-tangent planes (`POSES`, ψ from 1e-3 down to 3e-6, `:52-61`). It turns each sliver rigidly and asserts `topo::validate_geometric(turned) == Ok` (`:101`). Main is green on it.

- **Local**, on PR 9444's head `a5e6247f6d` (main merged into the gate), in CI's closure config with `--profile ci`, on the kernel shard at four threads. RSS was sampled every 5 s: 1.0 GB at 1 min, 4.5 at 4, 8.6 at 7, 12.5 at 10, and 13.7 GB at 11 min. That is about 1.3 GB a minute, linear. The kernel then OOM-killed it. Every other kernel test over the same 9,098 peaked under 180 MB.
- **Hosted**, on PR 9426's `test (kernel)` job 153029733005 (its merge ref into the gate, before main's merge): `SIGKILL [1784.782s] (2273/8224)`, and the run's summary is "2273/8224 tests run". The gate's kernel jobs since then read as finished, but they were cut short here.
- On PR 9444, four `test (kernel)` runs lost their hosted runner at about 80–85 minutes, with one runner taking the whole kernel partition.

A limit refuses typed, as `Budget`. Growing until the process is killed is a gate defect, whatever the body.

## Next

Find the pose and the structure that grows: the pose's ψ, and which memo or walk holds the memory. Then say whether a budget (`GATE_BUDGETS`, its pairs or depth) is meant to bound it, and why it does not.
