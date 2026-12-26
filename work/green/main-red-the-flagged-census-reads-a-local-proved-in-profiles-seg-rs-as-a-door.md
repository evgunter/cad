---
id: main-red-the-flagged-census-reads-a-local-proved-in-profiles-seg-rs-as-a-door
kind: issue
title: main-red: the flagged census panics on a local closure named proved in profile's seg.rs
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P1
cost: E
---

`flagged_census::every_shipped_site_cites_a_ledger_row_that_exists` (geom-core,
slow set) panics at `crates/geom-core/tests/flagged_census.rs:481`:

> crates/profile/src/seg.rs:1093: `proved` call with fewer than 3 arguments

Seen in the geom-core suite on PR 11135's head `3fc5a3ff4`. That PR touches
neither file: both are the same there as on main `0421eee51`. The row was not
run on main itself.

`proved` there is a closure that `axis_of` binds
(`crates/profile/src/seg.rs:1074`), and not the door `k_stats::proved`, which
takes a name, a margin and a reason. The census takes the call for the door's.
Which PR brought the red was not looked for. No shipped site is known to be
wrong, but the panic stops the census before it has read the rest.

**Owed.** The census sees a local binding of a door's name as no door, or the
closure gets another name.

## Closed

The cause was not the closure's name. `k_stats::proved` hands its `why` to
`k_stats::shown`, a door added on 2026-12-25 (e54f770533) that takes a reason
and cites no ledger row. The census did not name `shown` among such doors
(`NON_ROW_DOORS`), so it took it for a door that cites a row, `proved` for a
wrapper that forwards one, and every call of the name in the tree for a site.
`NON_ROW_DOORS` names `shown` now, and all 14 `flagged_census` rows pass.
(LEVER, PR 11210)
