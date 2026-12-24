---
id: main-red-the-slit-keels-every-door-row-runs-out-of-cell-pairs
kind: issue
title: Three keel slit rows (topo slow set) refuse on the cell-pair budget where they pin a crossing
status: open
opened: 2026-12-18
priority: P2
cost: M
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

## Merged from `main-red-the-slit-keel-at-interval-runs-out-of-cell-pairs`

### Measured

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

### Reproduction

```
cargo nextest run --profile ci --ignore-default-filter -p topo \
  -E 'test(/a_keel_on_the_floor_subtracts_as_a_slit::the_slit_reads_crossing_its_floor_at_interval$/)'
```

about 116 s locally at the default ε, with no slow-job environment.
No row in `work/` names it.

## Merged from `main-red-the-asymmetric-keels-slit-runs-out-of-cell-pairs`

### Measured

`crates/topo/tests/coincident_line_wedges.rs` `asymmetric_keels_subtract_as_a_valid_slit` (slow set) panics at
`crates/topo/tests/coincident_line_wedges.rs:274`:

```
at rest, shallow+steep, ring: the slit's walls meet, read Refused(Budget { stop: Pairs { max_cell_pairs: 65536 }, a: FaceKey(7v3), b: FaceKey(10v1) })
```

It is red on the merge base of PR 9032 (`71ff35a37c`), as that PR's
full review found (its NOTE N-1, `review/PR-9032/report.md` on
`oneround/review-sphere-cusp-1ed478fa`), and on PR 9032's head with
`origin/main` at `59a5012296` merged in (2026-12-18). The PR touches no
file the row reads, so it is main's.

### Reproduction

```
cargo nextest run --profile ci --ignore-default-filter -p topo \
  -E 'test(/coincident_line_wedges::asymmetric_keels_subtract_as_a_valid_slit$/)'
```

about 123 s locally at the default ε, with no slow-job environment.
No row in `work/` names it.
