---
id: main-red-geom-cores-recourse-roster-since-sign-within-moved-to-sym-scalar
kind: issue
title: Main red (slow set): geom-core's recourse roster lists sym.rs's sign_within site, which moved to sym/scalar.rs
status: closed
opened: 2026-12-12
closed: 2026-12-22
---

`geom-core::all recourse_roster::every_decided_name_is_read_and_every_site_is_listed`
(slow set) is red on main at `6de718b296`:

    an indirect site not listed: sym/scalar.rs: sign_within: band
    a listed indirect site the census no longer finds: sym.rs: sign_within: band

The roster lists `("sym.rs: sign_within: band", NOT_A_NAME)`
(`crates/geom-core/tests/recourse_roster.rs:173`); `115779d93d` ("sym: one
valuation function; Sym's fields private to sym::scalar") moved `Sym`'s
`Decide::sign_within` to `crates/geom-core/src/sym/scalar.rs:603`, so the
entry names a file the site left. The fix is the entry's file name, with
the same disposition; not fixed here (found by `boxfinish/read-door`'s
merge of main, where it is red on both trees).

**Closed 2026-12-22**: PR 9538 deletes geom-core's roster (PR 9460's step 2).
