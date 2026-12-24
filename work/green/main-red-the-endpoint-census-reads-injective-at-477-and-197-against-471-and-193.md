---
id: main-red-the-endpoint-census-reads-injective-at-477-and-197-against-471-and-193
kind: issue
title: main red: the certified endpoint census reads topo's injective.rs at 477 and 197 against its pin of 471 and 193
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P2
cost: E
---


## Finding

Found by EMBEDGATE `pole-joints` (PR 10055), merging main `7f0c81b154`.
`geom-core`'s
`certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
finds (477, 197) reads in `crates/topo/src/injective.rs` against the pin
of (471, 193). PR 10055 adds none in production: its diff there keeps the
count, and its two new reads are in tests, which the census does not count.
Which merges brought the six was not traced.

## Owed

The six reads found, each shown to ask `is_certified()` or argued at its
site, and then the pin.

**Re-read 2026-12-23 on main `1e3dde8e24` (GREEN orchestrator):** the pin is now (469, 193), and the census reads (478, 199) in `injective.rs`. Two more files have moved with it: `geom-brep/src/offset_meters.rs` reads (25, 16) against its pin of (22, 14), and `geom-brep/src/patch_bound.rs` reads (16, 6) against (8, 6). Local run: `cargo test -p geom-core --test all -- --include-ignored certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`.

**Interim pin, 2026-12-23 (GREEN, lane A, PR 10164).** Counted with
today's census over each first-parent merge since it was last green
(PR 9786, `01403ffc30`):

- `injective.rs`, 469 → 478 reads and 193 → 199 asking: EMBEDGATE's PRs
  9903, 9990, 10029 and 10064. PR 9967 took 2 away and lowered the pin
  by 2, so the other four were never pinned.
- `offset_meters.rs` (22 → 25, 14 → 16) and `patch_bound.rs` (8 → 16,
  6 → 6): BOXFINISH's PR 9843.

They reached main because this census is ignored (slow set), so their
gates did not run it. The census is pinned at main's counts. Its roster
notes argue the reads that ask and name the 12 that do not as not
dispositioned: `tied_at_vertex` 4 and `misses_by_a_rounding` 1 in
`injective.rs`, `crease_points` 1 in `offset_meters.rs`, and
`quotient_weights` 3 and `quotient_cells_where` 5 in `patch_bound.rs`.

CERTREAD's PR 9946 deletes `certified_endpoint_census.rs` and converts
every `lo`/`hi` read, so it retires this row. Its delete-vs-modify
conflict on that file resolves as the delete. This row stays open at P2
until PR 9946 lands.

## Closed (2026-12-24, tracker clean-up): moot

PR 9946 deleted the census (`crates/geom-core/tests/certified_endpoint_census.rs` is gone), so no count is pinned that a merge could move.
