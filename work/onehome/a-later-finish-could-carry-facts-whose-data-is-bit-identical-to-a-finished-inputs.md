---
id: a-later-finish-could-carry-facts-whose-data-is-bit-identical-to-a-finished-inputs
kind: issue
title: No finish carries part of a verdict: a Boolean result's untouched facts and the n-ary fold's finished materials are derived again
status: open
opened: 2026-11-11
priority: P3
cost: M
---

A cost and box-scalar follow-up from ONEHOME fork 259 (PR 6820).

## What

A move carries a finished body's certificates and verdict
(`topo::FinishedBody::moved`). A later finish does not: it re-derives
every fact from scratch, including those whose data is bit-identical to
a finished input's. Three sites finish such data:
- the product's aggregate (`crates/editor-core/src/product.rs`, the
  gather's one `T::finish`), whose sources are finished bodies, each
  grafted unchanged;
- `distribute::fused` (`crates/editor-core/src/eval/wire/distribute.rs`);
- a Boolean's result, whose faces and edges away from the cut are its
  operands' untouched.

Over a boxed motion, re-deriving a carried fact is also where readings
straddle (`work/shell/transform-rigid-recertifies-images-enclosed-apart.md`),
so carrying them is a box-scalar gain as well as a saving.

## Gate

Carry a fact only behind a from-scratch agreement pin: on the corpus, a
finish that carries agrees with one that re-derives, finding for
finding.

## Measurement ask

Measure the product of boxed-moved members at `Sym` once the cos 2π fix
lands: how many of its findings are carried facts re-derived, and what
carrying them would save.

## Merged from `the-n-ary-folds-material-graft-finishes-its-finished-materials-again` (2026-12-24)

The n-ary fold's material union (`topo::boolean::material`,
`crates/topo/src/boolean/material.rs`) grafts each folded material, a
finished body, beside the carved tool's standing solids and then runs
`T::finish` on the whole, so each material's verdict is derived a second
time. Only some of the solids are finished, so the `⊔`'s carry does not
fit: it needs a finish that derives the carved solids and carries the
grafted ones. Tier 3 is local to one solid, so the argument is the same.
The cost is unmeasured and no verdict is wrong.

## Narrowed (2026-12-24, tracker clean-up)

The first two of the three sites are done: the product's aggregate and
`distribute`'s assembly graft through `Assembled::graft_finished`, and
`finish_assembled` carries their arrivals' verdicts. What remains is the
partial carry: a Boolean's untouched faces and edges, and the material
graft below. Facts that must never be carried entity by entity, because
a graft or a cut adds neighbours: check 7, check 10, the 3′ census and
the embedding question (the families are listed on the closed
`carry-a-grafted-shell-s-local-verdict`).
