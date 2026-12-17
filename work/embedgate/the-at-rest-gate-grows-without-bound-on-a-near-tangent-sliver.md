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

## Measured (2026-12-16, PR 9444's head)

The test ran alone under a 9 GB virtual-memory cap, under gdb, catching the allocator's abort.

- **The pose: the first, ψ = 1e-5, φ = 0, L = 0** (`POSES[0]`). It fails during the split (`topo::splitting::split`), before any turn. The split side's `finish` asks the at-rest embedding question, and the process aborts on a single 12 GiB allocation, a `Vec` doubling.
- **The structure that grows is `k_stats`' verdict log.** `Sweep::run` asks the question inside `k_stats::unlogged("F41", …)` (`crates/topo/src/clearance.rs:2002`). That opens a `Bracket` (`crates/geom-core/src/k_stats.rs:921`), and every decision of the whole sweep is pushed onto it (`record_verdict`, `k_stats.rs:721`). They are dropped only when the sweep ends. A `Verdict` is a name, a sign and a role, about 24 to 32 bytes. So 13.7 GB is about 400 million decisions in 11 minutes, about 600,000 a second.
- **The decisions come from the departure arm's curved presentation.** The stack at the abort:
  - `certify_pair_in` → `departure` → `first_order` → `present` → `present_chart` → `present_curved` → `curved_walls` → `graph` → `graph_read`;
  - then `injective`'s rim graph (`injective.rs:1274`) → `cell_region::clear_of_arc_as` (`cell_region.rs:299`);
  - then `splitting::containment`'s arc walk (`ArcPieces::clear`, `geom::curves::on_carrier::point_walk`, bisecting pieces) → `decide`.
- **What bounds what.** One arc walk is bounded by `geom_core::bisect::PIECE_BUDGET` (4096 pieces). The sweep is bounded by `GATE_BUDGETS`: 65,536 cell pairs, depth 40. Nothing bounds how many decisions one pair's presentation makes across its cells, rims and arc walks. Nothing bounds the verdict log `unlogged` keeps, either. So the work is finite but has no budget a refusal reads, and the memory grows with it.

## Next

Two parts, of different size:
1. **Memory.** `unlogged` keeps verdicts that it drops unread (`drop(scope.finish())`). A bracket that counts nothing, or that discards verdicts as they come, would hold the log at constant size. `unlogged_but_escalations` keeps only the escalations it may relog. This is small. Alone it trades an OOM for a long run.
2. **Work.** A budget on a pair's presentation, its decisions or its arc walks charged to the pair, would refuse typed as `Budget` rather than run on. That is the fail-loud fix, and a design question: what the charge is, and where it sits.
