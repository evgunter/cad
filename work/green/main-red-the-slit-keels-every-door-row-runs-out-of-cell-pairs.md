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

**2026-12-27: still red, on another refusal.** On main at `c1b0de8e9ad` the
every-door row ends on `Refused(Sliver { predicate:
"topo::ClearanceRead::SelfGap", .. })` at the same line, and the interval row
on the cell-pair budget as before.

`crates/topo/tests/coincident_line_wedges.rs`
`asymmetric_keels_subtract_as_a_valid_slit` (slow set) is red again too, at line
274 on main at `d9dbe50565`, with the same refusal: `Sliver`, `SelfGap`, the same
length. Its own row was closed on 2026-12-24.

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

## 2026-12-25: `every_door_s_slit_reads_crossing_its_floor` refuses otherwise

On `4a79bda83b` (merged to main as `51bf6355a1`), at the default ε, the
`slab ∖ trench` door at the first pose now panics at the same assertion with

```
closed at both ends, at rest, slab ∖ trench: Refused(Sliver { predicate: "topo::ClearanceRead::SelfGap", a: FaceKey(2v1), b: FaceKey(7v5), near: Some(NearPart { shared: Edge(EdgeKey(21v3)), of: First, stranger: WholeEdge(EdgeKey(16v7)), length: (0.0, 1.1000000000000001e-8) }) })
```

`the_slit_reads_crossing_its_floor_at_interval` still stops at the cell-pair
budget there. When the refusal changed is not bisected.

## The third row stops elsewhere now (2026-12-25)

`asymmetric_keels_subtract_as_a_valid_slit` no longer spends its cell pairs:
it refuses as a `Sliver` at `SelfGap`, on main at `25653778f81` and already at
`eceb1b21f0e`, with the same keys. The other two rows read as above.

## Two of the three refuse otherwise now (2026-12-25)

On main at `1669d975848`, run alone at the default ε, all three rows are still
red, and two no longer spend the budget:

- `every_door_s_slit_reads_crossing_its_floor` (closed at both ends, at rest,
  slab ∖ trench) and `asymmetric_keels_subtract_as_a_valid_slit` (at rest,
  shallow+steep, ring) read `Refused(Sliver { predicate:
  "topo::ClearanceRead::SelfGap", … })`, near a shared edge and a stranger's
  whole edge, over a length of 0 to 1.1e-8.
- `the_slit_reads_crossing_its_floor_at_interval` still reads
  `Refused(Budget { … max_cell_pairs: 65536 … })`.

Not looked into. Seen on PR 11121's run of `topo`'s fast set, which holds all
three. (SCALAR)

## Still so (2026-12-27)

On main at `bc19e36a7bc`, all three are red in the words above: two a `Sliver` at `SelfGap` over a
length of 0 to 1.1e-8 near a shared edge, and `the_slit_reads_crossing_its_floor_at_interval` the
cell-pair budget. So the title's cause is one row's now.

## The same at ε 1e-6 (2027-01-02)

On main `00023a7daf5` and `f4e1aa9ab2c` the three read at 1e-6 as they do at the default ε: two the `Sliver` at `SelfGap`, over a length of 0 to 1.1e-5, and the interval row the cell-pair budget.
