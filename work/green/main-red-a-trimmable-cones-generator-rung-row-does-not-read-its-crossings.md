---
id: main-red-a-trimmable-cones-generator-rung-row-does-not-read-its-crossings
kind: issue
title: Main red at eps 1e-9: topo solid_contain::partial_rows::a_trimmable_cones_generator_rung_is_levered_over_its_balls_run fails its one assertion (carrier_roots is not Ok)
status: open
opened: 2026-12-01
priority: P1
cost: E
---


Found by ONEROUND's whole-face-verdicts lane (PR 7931's last pass, 2026-12-01) when it merged its base. Reproduced on a clean worktree of `oneround/ev-sector-bound` at `254f0cc81` (that branch merged level with `origin/main`), which holds none of PR 7931's diff:

```
CAD_TOLERANCE_EPS=1e-9 cargo nextest run --profile ci -p topo --lib -E 'test(/a_trimmable_cones_generator_rung/)'
FAIL topo solid_contain::partial_rows::a_trimmable_cones_generator_rung_is_levered_over_its_balls_run
panicked at crates/topo/src/solid_contain/partial_rows.rs:225:5:
the lead decides over the run, and the crossings read
```

The row arrived in `5a68176eb` and was last edited in `130705daf` (2026-11-30), both on main. It is in the `ci` profile's fast set (it ran in topo's `ci` pass, 1 of 4,380, the only red). A 4-core session box, debug build; not seen on a hosted runner (the hosted test shards were skipped on `254f0cc81`), so whether it is red there, or turns on this box's floating point, is not known. Not looked into further: what `carrier_roots` returns was not printed.
