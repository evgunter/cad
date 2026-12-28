---
id: main-red-the-endpoint-census-reads-478-in-topo-injective-against-a-pin-of-471
kind: issue
title: main is red: the certified endpoint census reads 478/197 in topo's injective.rs against a pin of 471/193, moved by PRs 9903, 9990 and 10029
status: open
opened: 2026-12-23
priority: P1
cost: E
---


Filed by PCERT (2026-12-23), whose lane met it on PR 10026. That diff does not touch the file.

## What

`certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
(`crates/geom-core/tests/certified_endpoint_census.rs`) is red on main at
`6c10d35b50`. Its entry for `crates/topo/src/injective.rs` is pinned at 471 reads, 193
of them behind an ask. The count at each merge to main, with that file taken from it:

| merge | reads | behind an ask |
|---|---|---|
| PR 9959 (`b0fa12b583`) | 471 | 193 |
| PR 9903 (`8de9f41200`, `embedgate/cylinder-node`) | 473 | 197 |
| PR 9990 (`d20741ea7c`, `embedgate/tied-proof-before-stuck`) | 477 | 197 |
| PR 10029 (`abfa3ec4bf`, `embedgate/graph-piece-and-heading`) | 478 | 197 |

The gate runs this row on any PR that touches geom-core, and there it is red whatever the PR does.

## What is needed

The number is not to be re-pinned alone. The census's message asks that each new read either ask
`is_certified()` by name or be argued safe at its site, with the file's note extended. Five reads behind
no ask came in with PRs 9990 and 10029 (4 and 1); PR 9903 added 4 behind one and took 2 away.

## Read 2026-12-26 (nothing run)

Is the census still red on main? It is no longer there: `crates/geom-core/tests/certified_endpoint_census.rs` does not exist on main, and no file under `crates/` or `scripts/` names it. `work/green/log.md` (2026-12-23, PR 10164) says that the count was pinned in the interim at what main produced, and that PR 9946 deletes the census and retires the row.
So nothing here can be red any more. What could be left of the row is its other half, whether the reads that asked nothing were each argued safe: the same log entry names 12 as not dispositioned. Not looked at here.
