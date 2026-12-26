---
id: patherror-display-renders-float-noise
kind: issue
title: Move the remaining crates' refusals onto the told quantity type, crate by crate
status: open
opened: 2026-08-30
refs: [1267, 7154]
priority: P2
cost: H
---

## The rule

`crates/geom-core/README.md`, "A number told to a person": a number a sentence quotes is one opaque told quantity that the refusal's payload holds, spelled by its role (given, computed, compared, offered), in the notation of whoever reads it. Ev ruled it on PR 7154.

## What is built

The type (`geom_core::Told`), `profile`'s refusals on it, the notation-taking rendering, and the gate `scripts/gates/told-quantity-fields.sh`. `Told` has no `Display` since PR 9462.

## What remains (2026-12-24)

One sweep per crate over the refusals that still format a number themselves. The crates are listed in `scripts/gates/told-quantity-fields.uncovered`, and each sweep deletes its crate's line. The censuses are on the per-crate rows, `<crate>-refusals-say-metres-and-carry-their-lever-as-prose`. This row closes when that file is empty.

It is P2 by Ev's word of 2026-11-22: work that is only about how a number is formatted is skipped or P2 once the P0s are done.

## Read 2026-12-26 (nothing run)

Which crates are left: `told-quantity-fields.uncovered` lists 18 (bvh, editor-core, geom, geom-brep, geom-core, mesh, pncad, pncad-py, quantity, source-scope, step-export, step-import, stl, sweep, test-utils, topo, verbs, viewer).

The censuses on the per-crate rows overcount. Reading how each file is declared, 40 of `geom-brep`'s 117 production lines and 14 of `topo`'s 42 are in test modules, and two and four more were in files that are gone. That leaves about 75 and 24. `pncad-py`'s matches are all `__repr__` text and `step-export`'s one is written into the exported file, so neither is a refusal.

By size the smallest real sweeps are `mesh` and `geom`; `geom-brep`'s `ssi.rs` is the largest single file.
