---
id: main-red-the-endpoint-census-trails-pr-9527s-reads-in-ruling-certify-and-enclose
kind: issue
title: Main red since PR 9527: the certified-endpoint census reads pair_section/ruling.rs at (17, 17), ssi/certify.rs at (40, 10) and ssi/enclose.rs at (51, 40) against pins of (9, 9), (30, 4) and (48, 37)
status: open
opened: 2026-12-17
priority: P1
cost: E
---

## Finding

`geom-core`
`certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
(`crates/geom-core/tests/certified_endpoint_census.rs:1346`, slow set) is
red on main `2c4601fa37`. Found by EMBEDGATE while merging that main into
`embedgate/gate` (branch `embedgate/main-into-gate-1217`), default ε,
`--profile ci --ignore-default-filter`. Three files are off their pins:

| file | tree (reads, asking) | pin |
|---|---|---|
| `crates/geom-brep/src/pair_section/ruling.rs` | (17, 17) | (9, 9) |
| `crates/geom-brep/src/ssi/certify.rs` | (40, 10) | (30, 4) |
| `crates/geom-brep/src/ssi/enclose.rs` | (51, 40) | (48, 37) |

Why this is main's red, not the merge's:
- the three files are byte-identical to main's on the merge branch, and
  their census pins are untouched there (the branch re-pins only
  `topo/src/clearance.rs`);
- the census counts reads from source text alone.

So main's own tree reads these counts.

**Where they came from.** The pin last moved at `6937eac561`. Since then
every commit to the three files is sectcone's r3-node-exit work, merged as
PR 9527 (`d990453b51`):
- `670abc2d90`, `1fa3c54497`, `670bdf30fe`, `18b4d1d473`, `3a0cca50db`,
  `af58b2650e`, `8ef3c9674b`, `4b9c6a2430`, `4c6f5220ce`.

The new reads have not been traced one by one. A rough per-function
count of `.lo()`/`.hi()` puts `ssi/enclose.rs`'s three in `apex_alone`,
which asks `is_certified()`, and some of `ssi/certify.rs`'s in its `pad`.
The census is slow-set, so the per-PR run did not read it.

## Fix

Disposition each new read in its file's roster note: say whether it asks
`is_certified()` by name or is argued safe at its site. Then re-pin the
three rows. The census message says the same.

