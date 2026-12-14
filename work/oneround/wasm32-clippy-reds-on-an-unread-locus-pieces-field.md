---
id: wasm32-clippy-reds-on-an-unread-locus-pieces-field
kind: issue
title: main is red: wasm32 clippy denies Locus::Pieces's unread 'over' field (its reader compiles only under test-support)
status: closed
opened: 2026-12-06
priority: P0
cost: E
refs: [8462]
closed: 2026-12-11
---


Filed by the GRAPH orchestrator. PR 8462's `viewer app feature
(wasm32)` job failed at its wasm32 clippy step with
`field 'over' is never read` at `crates/geom-brep/src/extent.rs`
(`Locus::Pieces`). The field's only reader is the arm in
`run_from_edge_by_covers`, which compiles only under `test` or the
`test-support` feature, and wasm32 clippy builds without them, so
`-D dead-code` fires. The field came with main's f933e28f49
(spline-locus). Every PR that runs the wasm job is red until it is
fixed (run 47623457780). Either read `over` outside the test feature,
or gate the field on the same cfg as its reader. P0 because PR CI is
red for every viewer PR.

## Closed

Fixed on main before this row was filed, by `e81b5617af` (2026-12-05):
`Locus::Pieces`'s `over` field carries
`#[cfg_attr(not(any(test, feature = "test-support")), allow(dead_code))]`.
Read on 2026-12-11: the nightly's wasm32 and viewer jobs are green.
