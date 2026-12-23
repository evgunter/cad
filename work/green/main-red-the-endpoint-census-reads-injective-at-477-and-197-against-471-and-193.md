---
id: main-red-the-endpoint-census-reads-injective-at-477-and-197-against-471-and-193
kind: issue
title: main red: the certified endpoint census reads topo's injective.rs at 477 and 197 against its pin of 471 and 193
status: open
opened: 2026-12-23
priority: P1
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
