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

## Read 2026-12-26 (nothing run)

Why the census takes `proved` for a door at all, though `NON_ROW_DOORS`
(`crates/geom-core/tests/flagged_census.rs`) names it, at `3fc5a3ff4` too:
it comes back in as a wrapper of `k_stats::shown`.

- `shown` is `pub`, takes `why: &'static str`, and is not in
  `NON_ROW_DOORS`. So `home_doors` makes it a door, with `why` as its row.
- `k_stats::proved` calls `shown(name, margin, Band::least(), why)`.
  `forwarding_door` reads that as a forwarded row, and `door_sites_among`
  adds a wrapper `proved` with index 2 and `home: None`. Its `own` test
  looks only in the roster, which leaves the non-doors out.
- For a door with no home, `reach` answers `Site` for every event of that
  name and does not look at its binding. So the closure in `axis_of` counts.

`shown`'s `why` is `one_sided`'s, an argument in words, and `one_sided` is
in the list. So the next step is likely to add `shown` there: neither owed
fix above is then needed for this panic. Left as it is, the call sites of
`shown` would likely be reported next, their words read as ledger rows.
Whether another door brings `proved` back some other way needs the run.

## Closed

The cause was not the closure's name. `k_stats::proved` hands its `why` to
`k_stats::shown`, a door added on 2026-12-25 (e54f770533) that takes a reason
and cites no ledger row. The census did not name `shown` among such doors
(`NON_ROW_DOORS`), so it took it for a door that cites a row, `proved` for a
wrapper that forwards one, and every call of the name in the tree for a site.
`NON_ROW_DOORS` names `shown` now, and all 14 `flagged_census` rows pass.
(LEVER, PR 11210)
