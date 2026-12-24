---
id: main-red-the-endpoint-census-reads-patch-bound-at-16-and-offset-meters-at-25
kind: issue
title: main red: the certified endpoint census reads patch_bound.rs at 16 and offset_meters.rs at 25 against pins of 8 and 22
status: closed
opened: 2026-12-23
priority: P1
cost: E
closed: 2026-12-23
---

**Closed 2026-12-23.** Main deleted the census with the reads that it counted
(`31c4670d0b`): `Bounds::lo` and `Bounds::hi` are gone, and the read that does
not ask is listed in `clippy.toml`.

## Finding

Found by EMBED's `rest-beside-a-spline` lane, merging main `5c9d843333`.
`geom-core`'s
`certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
finds more reads than its pins in three files, each the same as main's in
that merge:

| file | reads (all, that ask) | pin |
|---|---|---|
| `crates/geom-brep/src/patch_bound.rs` | 16, 6 | 8, 6 |
| `crates/geom-brep/src/offset_meters.rs` | 25, 16 | 22, 14 |
| `crates/topo/src/injective.rs` | 478, 199 | 469, 193 |

The last has a row at an earlier count
(`main-red-the-endpoint-census-reads-injective-at-477-and-197-against-471-and-193`).
Which merges brought the reads was not traced.

## Owed

The new reads of the first two files, each shown to ask `is_certified()` or
argued at its site, and then the pins.
