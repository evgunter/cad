---
id: main-red-the-endpoint-census-drifts-in-offset-meters-patch-bound-and-injective
kind: issue
title: Main red: the certified-endpoint census reads offset_meters.rs 25/16, patch_bound.rs 16/6 and injective.rs 478/199 against its pins
status: closed
opened: 2026-12-23
priority: P1
closed: 2026-12-24
---


Read on a branch that changes none of the three files, at merge base
`2ae3bc967f`, by `cargo nextest run --ignore-default-filter -p geom-core`,
`certified_endpoint_census`:

| File | Read | Pinned |
| --- | --- | --- |
| `crates/geom-brep/src/offset_meters.rs` | 25, 16 | 22, 14 |
| `crates/geom-brep/src/patch_bound.rs` | 16, 6 | 8, 6 |
| `crates/topo/src/injective.rs` | 478, 199 | 469, 193 |

## Done when

Each new read is judged by the census's own rule and the pins agree.

## Closed (2026-12-24)

A duplicate of
`main-red-the-endpoint-census-reads-injective-at-477-and-197-against-471-and-193`.
GREEN's lane A interim-pinned the census at exactly these reads in PR
10164 (injective 478/199, offset_meters 25/16, patch_bound 16/6). That row
stays open at P2 until CERTREAD's PR 9946 retires the census.
