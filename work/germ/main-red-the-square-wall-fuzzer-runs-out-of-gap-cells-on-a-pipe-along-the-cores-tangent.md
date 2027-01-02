---
id: main-red-the-square-wall-fuzzer-runs-out-of-gap-cells-on-a-pipe-along-the-cores-tangent
kind: issue
title: Main red on one seed: section_cert's square-wall fuzzer, a pipe along the core's tangent runs out of gap_cells
status: open
opened: 2026-12-25
priority: P2
cost: E
---


`boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section`
(`crates/topo/src/boolean/section_cert/square_search.rs`, slow set) draws its
poses at random, and failed with 6 mismatches in the hosted slow set of PR 10504
(job 159966915916), whose diff touches nothing that it calls:

```
CAD_FUZZ_SEED=0xc0ee5b4e3bb0959f CAD_FUZZ_EFFORT=1
a pipe along the core's tangent: R 7.255628861189837, r 4.969784112361432,
(e, z0, rc) (7.255628798729158, -0.000000008969969859310899, 4.969784112361432),
tilt 0: not classified: Spent(RanOut { … name: "gap_cells", … size: 16384 …, spent: 16384 })
```

The other two poses are of the same family, with `R` 2.80 and 0.064. In each the
pipe's radius is the tube's to a few 1e-9 and its axis lies as near the core's
tangent, and the answer is a typed refusal for the budget, in both orders. Not
replayed on main alone.

Main fails so itself: nightly 51731502766, at `977a256b55`, with
`CAD_FUZZ_SEED=0xfa7643d1e504c41b`. PR 11006's slow set found a third seed,
`0xc0e2d0455846fd9b` (job 160056649133): `R` 1.48, `r` 0.998, untilted, both orders.

**Done** when such a pose is classified, or the row takes the typed refusal
there as an answer and says why.

Two more seeds, 2026-12-25 (SCALAR, PR 11121's run of `topo`'s fast set):
`CAD_FUZZ_SEED=0x47cd54cda726f771` on main alone at `1669d975848`, 6 mismatches,
and `0x5204923f53a7446a` on that PR's branch, 12, both at `CAD_FUZZ_EFFORT=1`.
Neither was replayed on the other.

Two more, 2026-12-26 (SECTARMS, PR 10955), each with 2 mismatches on that PR's
branch and the same 2 on main alone at `361b92a4ee`: `0x305335c5fb177649` at
ε 1e-9 and `0x0dc4be562db20ac6` at ε 1.37e-12.

That branch at `2f19e55219` drew two more, 2 mismatches each, not replayed on
main: `0x12afbfd6f641d63c` at ε 1e-9 and `0xfc9c056ff2e37fad` at ε 1e-6.
