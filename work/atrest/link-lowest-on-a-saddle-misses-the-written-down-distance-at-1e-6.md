---
id: link-lowest-on-a-saddle-misses-the-written-down-distance-at-1e-6
kind: issue
title: link's lowest_on over a saddle misses the written-down distance by 3e-5 to 3e-4 on three fuzz seeds, one at the default ε
status: closed
opened: 2026-10-29
priority: P2
cost: M
closed: 2027-01-02
branch: pointlink/an-edges-least
pr: 12523
---


Found by PR 5993's CI (`test (kernel)`, the `eps 1e-6` row), on a fuzz
seed of that run; it reproduces on its own:

```
CAD_FUZZ_SEED=0x5699dbe74052c908 CAD_FUZZ_EFFORT=1 CAD_TOLERANCE_EPS=1e-6 \
  cargo nextest run -p topo -E 'test(offset_and_lowest_on_meet_the_written_down_distance)'
```

`crates/topo/src/link/oracle_rows.rs:197`
(`offset_and_lowest_on_meet_the_written_down_distance`): "saddle: lowest
on `(-0.2489, 0.1747, -0.9780)`–`(0.8229, -0.9041, 0.8776)` reads
`Ok(-0.24908527011923037)`, not `-0.24890389375700672`", a miss of
`1.8e-4`, far past ε. `link` reads only `geom` and `geom_core`, which
PR 5993 does not touch, so the seed finds it on main as well. The seed
is drawn per run, so the row is green on most runs.

Moved from `work/issues/` to `work/atrest/` on 2026-11-03, when the `work/issues/` bucket was retired (Ev's direction, in chat); id and body unchanged.

## A seed that misses at the default ε (2026-11-06, ROUND orchestrator)

PR 6545's CI (`test (kernel)`, run 42186031508, the default-ε step, on a
diff that touches only `crates/profile`) failed this fuzzer on seed
`0x3e00588bb053d934`: "saddle: lowest on `(-0.48659, -0.02439, 0.23583)`–
`(0.23401, -0.17749, -0.64727)` reads `Ok(-0.17752512685757127)`, not
`-0.1774917394754434`", a miss of 3.3e-5 at ε = 1e-9. So the class is
not confined to the 1e-6 row, and it can red any PR's kernel shard on a
random seed. Reproduce:

```
CAD_FUZZ_SEED=0x3e00588bb053d934 CAD_FUZZ_EFFORT=1 \
  cargo nextest run -p topo -E 'test(offset_and_lowest_on_meet_the_written_down_distance)'
```

## Merged from link-oracle-saddle-lowest-on-misreads-at-1e-6

A third seed of the same fuzzer, `0x370a9acaa1355477` at 1e-6: the
saddle's lowest on `(0.20499, -0.61401, 0.18795)`–`(-0.14204, 0.94118,
-0.90094)` reads -0.142313290562546, not -0.14203717144214023, a miss of
2.8e-4. Pin the seeds as deterministic rows beside the fix, which is
either in the `lowest_on` reading of a saddle or in the oracle's
written-down value.

## Closed (2027-01-02)

A saddle has no least to miss: `lowest_on` is a door of an edge's link alone (`EdgeLink`, `crates/topo/src/link/edge.rs`),
and the row that drew these seeds, `offset_and_lowest_on_meet_the_written_down_distance`, asks it at a ridge and a trough.
Which of the two was wrong at a saddle was not looked for.
