---
id: main-red-the-endpoint-census-reads-477-and-197-in-injective-since-9903-and-9990
kind: issue
title: "Main red (slow set): the endpoint census reads 477/197 in topo/src/injective.rs against a pin of 471/193, since PRs 9903 and 9990"
status: open
opened: 2026-12-23
priority: P2
cost: E
refs: [main-red-the-endpoint-census-reads-382-in-topo-injective-against-a-pin-of-372]
---

Filed by SECTARMS's orchestrator, 2026-12-23, from the slow-set job of
PR 9826, which does not touch the file.

`certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
(`crates/geom-core/tests/certified_endpoint_census.rs:1454`) is red on
bare main `c0ebea16df`. One entry differs: `crates/topo/src/injective.rs`
at 477 reads and 197 asking, against the pin's 471 and 193 (`:949-951`).

The test was run with each of the last seven merged states of
`injective.rs` against that main's pin:

| main at | merge | reads | asking |
|---|---|---|---|
| `b0fa12b583` and the four before it | PR 9959 and earlier | 471 | 193 |
| `8de9f41200` | PR 9903 | 473 | 197 |
| `d20741ea7c` | PR 9990 | 477 | 197 |

So PR 9903 adds two reads and four that ask, and PR 9990 adds four reads
that do not ask. The four are what the census is for: each has to ask
`is_certified()`, or be argued safe in the file's note. No one has read
them for this row.
