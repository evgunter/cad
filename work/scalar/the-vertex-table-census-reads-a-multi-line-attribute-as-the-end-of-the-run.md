---
id: the-vertex-table-census-reads-a-multi-line-attribute-as-the-end-of-the-run
kind: issue
title: raw_door_census is red on main: a multi-line #[allow] above sweep's test_support hides its test cfg
status: closed
opened: 2026-12-03
closed: 2026-12-24
---


`profile::all raw_door_census::no_production_source_writes_a_vertex_table`
(a slow-set row) is red on main: it reports thirteen lines of
`crates/sweep/src/test_support.rs` and
`crates/sweep/src/test_support/keyed.rs` as production source writing a
vertex table by hand.

The census exempts a file module declared behind a test cfg
(`gated_module_files`, `crates/profile/tests/raw_door_census.rs:224`),
reading the attribute run above the declaration with `attributes_above`
(`crates/profile/tests/raw_door_census.rs:103`), which walks up while a
line starts with `#[`. Since `d5acf8b3f3` the declaration in
`crates/sweep/src/lib.rs:144` reads

```
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[allow(
    clippy::disallowed_methods,
    reason = "…"
)]
pub mod test_support;
```

and the line above `pub mod test_support;` is `)]`, so the run is empty,
the cfg is not seen, and the module's files are read as production.
The same walk over `origin/main`'s file returns the empty run.

Seen on PR 8169 (run 47278813785, `test (kernel)`), which touches
neither the census nor that declaration. No default-filter run reaches
the row, which is why main's CI is green.

What it needs: `attributes_above` to take a whole attribute, however
many lines it spans (or the `#[allow]` on one line), and a row in the
census's own tests for a multi-line attribute between the cfg and the
`mod`.

## Closed (2026-12-24, tracker clean-up): merged into `main-red-the-raw-door-census-names-sixteen-lines-of-sweeps-test-support`

One red test. This row has its cause, which is carried there.
