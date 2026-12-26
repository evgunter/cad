---
id: main-red-the-flagged-census-reads-a-local-proved-in-profiles-seg-rs-as-a-door
kind: issue
title: Main red (slow set): geom-core's flagged_census panics at profile's seg.rs, reading a local closure named proved as a door
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P2
cost: E
---


`flagged_census::every_shipped_site_cites_a_ledger_row_that_exists`
panics at `crates/profile/src/seg.rs:1093`, "`proved` call with fewer than
3 arguments". The call is to a local closure.

**Cause.** `k_stats::proved` hands its `why` to `k_stats::shown`, a door
added on 2026-12-25 (e54f770533) that takes a reason and cites no ledger
row. The census did not name `shown` among such doors (`NON_ROW_DOORS`), so
it took it for a door that cites a row, `proved` for a wrapper that forwards
one, and every call of the name `proved` in the tree for a site.

## Closed

`NON_ROW_DOORS` names `shown`. All 14 `flagged_census` rows pass.
(LEVER, PR 11210)
