---
id: main-red-the-bulge-tables-carry-an-unlisted-surface-radius-positive
kind: issue
title: Main red: m10_bulge_interval's three split tables decide surface_radius_positive [0, 2], which none lists
status: open
opened: 2026-12-02
priority: P1
---



Filed by SPLICE's `the-curve-face-poses-lies-and-c2-limb-2-certify-one-claim-twice` lane (PR 7923), whose `test (app)` job's slow set failed on it on its merges with main on 2026-12-02. It is not that PR's: main's tip fails it the same way with the PR absent.

## Measured

`crates/editor-core/tests/m10_bulge_interval.rs`, its three split tables (slow set):
`m10_bulge_the_bosss_split_at_the_nominal`, `m10_bulge_the_d_tabs_literal_split_at_the_nominal`, `m10_bulge_the_d_tabs_parameter_split_at_the_nominal`. Each reds in `m10_8_harness.rs`'s `assert_split`:

```
these moved at the nominal (symbolic/numeric): []; and these decided but the pinned table does not list them: ["surface_radius_positive [0, 2]"]
```

- Hosted: PR 7923's runs 46856634831 and 46865027361 (`test (app)`, slow set).
- Locally on main at `cff2be1fe6`, with no PR in the tree: the same three rows, the same message.
- The decisions are the radius witness's mint (`geom::Radius::of`, row `surface_radius_positive`, `crates/geom/src/surfaces/radius.rs`), two numeric per document, taken where sweep's extrude mints its walls' radii (`crates/sweep/src/extrude.rs`). The witness landed with `51246aa50` and `e415a547c` (both in main), and none of the three tables lists the row.

## Owed

Re-pin each table with `surface_radius_positive` at the count measured, with its account (the extrude's radius mint), or say why the mint should not decide on the document's nominal.
