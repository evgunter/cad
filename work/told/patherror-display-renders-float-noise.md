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
