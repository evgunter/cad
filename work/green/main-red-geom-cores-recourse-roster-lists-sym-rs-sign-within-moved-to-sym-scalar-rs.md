---
id: main-red-geom-cores-recourse-roster-lists-sym-rs-sign-within-moved-to-sym-scalar-rs
kind: issue
title: Main red (slow set): geom-core's recourse_roster lists sign_within's band read in sym.rs, which main moved to sym/scalar.rs
status: closed
opened: 2026-12-13
priority: P2
cost: E
closed: 2026-12-15
---

Measured on main `41f63f7723` by BOXFINISH's slots lane (PR 8532's review fixes), 2026-12-12, CI's default eps: `geom-core` `recourse_roster::every_decided_name_is_read_and_every_site_is_listed` (`crates/geom-core/tests/recourse_roster.rs:188`) fails with

```
an indirect site not listed: sym/scalar.rs: sign_within: band
a listed indirect site the census no longer finds: sym.rs: sign_within: band
```

The site moved file (`crates/geom-core/src/sym.rs` to `crates/geom-core/src/sym/scalar.rs`) and the roster still names the old path. The repair is the roster line's path; whether the read is otherwise the same is the re-pinning lane's to confirm. A slow-set row: no PR that moves a site runs it (`work/ciw/census-source-reading-tests-leave-the-slow-set.md`).

SYM's closed `a-root-square-substitution-forms-the-product-the-work-bound-refuses` saw the same red at its merge base (`06d3bd1b3b`) and recorded it as main's; no open row held it.

## Closed

Fixed by `1fd722d32` (merged with PR 9241, SCALAR's `scalar/a-kept-crossing-is-placed-with-its-reach`): the roster line now names `sym/scalar.rs: sign_within: band` (`crates/geom-core/tests/recourse_roster.rs:174`). That PR did not close this row. PICKUP re-read the test on main 5e22e8186 on 2026-12-15 and it passes, so this row is closed as already done.
