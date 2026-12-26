---
id: main-red-the-asymmetric-keels-slit-runs-out-of-cell-pairs
kind: issue
title: the asymmetric keels' slit row (topo slow set) refuses on the cell-pair budget on main
status: closed
opened: 2026-12-18
closed: 2026-12-24
priority: P2
cost: E
---


## Measured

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

## Reproduction

```
cargo nextest run --profile ci --ignore-default-filter -p topo \
  -E 'test(/coincident_line_wedges::asymmetric_keels_subtract_as_a_valid_slit$/)'
```

about 123 s locally at the default ε, with no slow-job environment.
No row in `work/` names it.

## Closed (2026-12-24, tracker clean-up): merged into `main-red-the-slit-keels-every-door-row-runs-out-of-cell-pairs`

The same work: one lane would do both in one change. Its text is carried there.

## The refusal since

On main at `d9dbe50565` (2026-12-26), at the default ε, the row gets past the
budget and refuses in band (`crates/topo/tests/coincident_line_wedges.rs:274`):

```
at rest, shallow+steep, ring: the slit's walls meet, read Refused(Sliver { predicate: "topo::ClearanceRead::SelfGap", a: FaceKey(2v1), b: FaceKey(7v3), near: Some(NearPart { shared: Edge(EdgeKey(26v3)), of: First, stranger: WholeEdge(EdgeKey(17v3)), length: (0.0, 1.1000000000000001e-8) }) })
```

`every_door_s_slit_reads_crossing_its_floor` refuses alike
(`main-red-the-slit-keels-every-door-row-runs-out-of-cell-pairs.md`).
