---
id: main-red-the-slit-keels-every-door-row-runs-out-of-cell-pairs
kind: issue
title: the slit keel's every-door row (topo slow set) refuses on the cell-pair budget on main
status: open
opened: 2026-12-18
priority: P2
cost: E
---


## Measured

`crates/topo/tests/a_keel_on_the_floor_subtracts_as_a_slit.rs` `every_door_s_slit_reads_crossing_its_floor` (slow set) panics at
`crates/topo/tests/a_keel_on_the_floor_subtracts_as_a_slit.rs:387`:

```
closed at both ends, at rest, slab ∖ trench: Refused(Budget { stop: Pairs { max_cell_pairs: 65536 }, a: FaceKey(7v5), b: FaceKey(12v1) })
```

It is red on the merge base of PR 9032 (`71ff35a37c`), as that PR's
full review found (its NOTE N-1, `review/PR-9032/report.md` on
`oneround/review-sphere-cusp-1ed478fa`), and on PR 9032's head with
`origin/main` at `59a5012296` merged in (2026-12-18). The PR touches no
file the row reads, so it is main's.

## Reproduction

```
cargo nextest run --profile ci --ignore-default-filter -p topo \
  -E 'test(/a_keel_on_the_floor_subtracts_as_a_slit::every_door_s_slit_reads_crossing_its_floor$/)'
```

about 126 s locally at the default ε, with no slow-job environment.
No row in `work/` names it.
