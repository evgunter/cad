---
id: main-red-the-slit-keel-at-interval-runs-out-of-cell-pairs
kind: issue
title: the slit keel's Interval row (topo slow set) refuses on the cell-pair budget on main
status: closed
opened: 2026-12-18
closed: 2026-12-24
priority: P2
cost: E
---


## Measured

`crates/topo/tests/a_keel_on_the_floor_subtracts_as_a_slit.rs` `the_slit_reads_crossing_its_floor_at_interval` (slow set) panics at
`crates/topo/tests/a_keel_on_the_floor_subtracts_as_a_slit.rs:465`:

```
closed at both ends, at rest, at Interval: Refused(Budget { stop: Pairs { max_cell_pairs: 65536 }, a: FaceKey(7v5), b: FaceKey(12v1) })
```

It is red on the merge base of PR 9032 (`71ff35a37c`), as that PR's
full review found (its NOTE N-1, `review/PR-9032/report.md` on
`oneround/review-sphere-cusp-1ed478fa`), and on PR 9032's head with
`origin/main` at `59a5012296` merged in (2026-12-18). The PR touches no
file the row reads, so it is main's.

## Reproduction

```
cargo nextest run --profile ci --ignore-default-filter -p topo \
  -E 'test(/a_keel_on_the_floor_subtracts_as_a_slit::the_slit_reads_crossing_its_floor_at_interval$/)'
```

about 116 s locally at the default ε, with no slow-job environment.
No row in `work/` names it.

## Closed (2026-12-24, tracker clean-up): merged into `main-red-the-slit-keels-every-door-row-runs-out-of-cell-pairs`

The same work: one lane would do both in one change. Its text is carried there.
