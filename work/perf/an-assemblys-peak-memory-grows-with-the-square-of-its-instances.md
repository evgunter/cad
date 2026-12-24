---
id: an-assemblys-peak-memory-grows-with-the-square-of-its-instances
kind: issue
title: An assembly's peak memory grows with about the square of its instances: 5.9 GB at 3,000 plain bolts
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P1
cost: M
branch: perf/one-table-of-facts
pr: 10526
---

Measured on `newverbs/thread-scale-probe` (`probes/thread-scale`, 2026-12-24;
4 cores, release, debug assertions off). The spring is a square wire lofted
through 193 stations, with 1,544 control points, standing in for a bolt.

Peak memory while N separated instances under one assemble node are
evaluated and gathered, for a plain bolt of 5 faces: 74 MB at 300, 0.69 GB
at 1,000, 5.9 GB at 3,000, about n^1.9. The spring gives 1.48 GB at 1,000.
By that fit 15 GB runs out between 3,000 and 5,000 instances.

**Likely cause**, from a heap profile at 100 and from reading the code, and
not proved for the whole curve: `Tier3Facts::grafted_into`
(`crates/topo/src/rest_facts.rs`) keeps each arrival's carried verdict in
`SecondaryMap`s that are indexed by the growing body's keys, so the copy
that arrives i-th holds a table as long as everything before it.

Beside it, and not this row: putting N instances in one edit at a time takes
time as n² (53 s at 3,000).
