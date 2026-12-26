---
id: main-red-the-flagged-census-reads-every-reading-method-as-a-door
kind: issue
title: Main red (slow set): the flagged census reads every call named reading as the new one-sided door
status: closed
opened: 2026-12-24
closed: 2026-12-24
---


`geom-core::all flagged_census::every_shipped_site_cites_a_ledger_row_that_exists` panics:

```
crates/editor-core/src/stackup.rs:1048: `reading` call with fewer than 1 arguments
```

`20dcafcbeb4` (2026-12-24) gave `k_stats` a door `Wanting::reading(why, work)`. The census takes a door of `k_stats` defined in an `impl` as a method, and counts every `.reading(..)` call in the tree as a site of it. `stackup.rs` calls its own `self.reading()`, which takes no argument, and so do others: `reading()` is a common accessor.

Seen in the slow set of PR 10678, run 51614752999, on main at `048ac657fa5`. That branch touches neither `stackup.rs` nor `k_stats.rs`.

Fix: give the door a name of its own, as its neighbours have, or have the census place a method call by its receiver.

## Closed

The census lists it with the other `k_stats` fns whose text parameter is a
sentence and no row (`NON_ROW_DOORS`).
