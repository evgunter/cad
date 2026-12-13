---
id: main-red-the-endpoint-census-reads-366-in-topo-injective-against-a-pin-of-364
kind: issue
title: Main red (slow set): the endpoint census reads 366 endpoint reads in topo/src/injective.rs against a pin of 364
status: open
opened: 2026-12-13
priority: P2
cost: E
---

Measured on main `41f63f7723` by BOXFINISH's slots lane (PR 8532's review fixes), 2026-12-12, CI's default eps: `geom-core` `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned` (`crates/geom-core/tests/certified_endpoint_census.rs:1262`) reads `("crates/topo/src/injective.rs", 366, 141)` where the pin holds `364`; every other file matches. Two endpoint reads were added to `injective.rs` without the census's disposition (the row's message: a new read asks `is_certified()` by name or is argued safe at the site, with its file's remainder note extended). The last commits to the file on main are the embedsmooth/iso-mint merge and PR 8898's review fixes (`274c0dbd923`); which of them added the two is not bisected. A slow-set row: see `work/ciw/census-source-reading-tests-leave-the-slow-set.md`.
