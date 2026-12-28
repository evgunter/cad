---
id: main-red-a-boxed-lofts-two-copies-escalate-four-contacts-the-nominal-does-not
kind: issue
title: Main red: over its box a loft placed twice in one place escalates four contacts that its census at f64 does not
status: closed
opened: 2026-12-24
priority: P0
closed: 2026-12-26
pr: 10798
---


Found by SMOOTH's `smooth/arc-to-end` lane. Its diff touches no loft and
no census, and the failure is the same on main without it.

## Measured

On main `ddbcec5b843`, default ε:

```
RUST_MIN_STACK=8388608 cargo nextest run -p editor-core --test all --ignore-default-filter \
  -E 'test(a_boxed_lofts_copies_census_as_at_the_nominal)'
```

fails after 99 s at
`crates/editor-core/tests/a_boxed_lofts_copies_census_as_at_the_nominal.rs:77`,
"the same findings over the box". The runs of overlapping rails, asserted
just before it, agree. The kinds do not: 37 findings over the box, 33 at
`f64`. The four extra have `ValidationError` discriminant 74, which
counting the enum's variants in order makes `CensusEscalated`
(`crates/topo/src/validate.rs`). The other kinds agree in number.

The test is in the slow set (`.config/nextest.toml`), so no PR's gate
ran it. It landed with PR 9750
(`a-boxed-lofts-census-walks-its-spline-edge-pairs-past-any-practical-memory`).
Not bisected.

**Closed 2026-12-26.** The row passes on main at 6f56cef9e00 (default ε, 60 s): the same
findings over the box as at `f64`. PR 10798 cured it.
