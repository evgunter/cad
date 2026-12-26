---
id: a-duals-plain-constant-reads-every-slot-and-its-readers-select-by-tangent
kind: issue
title: SpanLocate::plain_constant at a dual reads the tangent, and its readers pick a basis or a branch by it, so a seeded build selects by its derivative
status: dispatched
opened: 2026-12-13
priority: P1
cost: M
branch: curve/duals
---

Found by the dual delta review of PR 8532 (BOXFINISH, `a-duals-tangent-holds-a-compiled-count-of-slots`), filed by its implementer; the sibling of MSOLVE's `a-mate-charts-aligned-test-at-a-dual-reads-every-slot-and-selects-by-tangent`, same class. Not changed there.

## The site

`SpanLocate::plain_constant` for a dual (`crates/geom-core/src/dual.rs`, `impl SpanLocate for Dual<T, D>`) is the value's plain constant only where every slot of the tangent is exactly zero, and `None` otherwise. Its readers SELECT with it:

- `Weights::constant` (`crates/geom-core/src/spline/weights.rs`): the polynomial basis over the rational one;
- `Curve3::same_content` (`crates/geom/src/curves.rs`) and `topo::region`'s matching comparison (`crates/topo/src/region.rs`);
- `topo::link`'s `reach_from_axis` (`crates/topo/src/link.rs`, `parts.iter().all(|c| c.plain_constant() == Some(0.0))`): zero against the `AtTheAxis` refusal;
- `geom-brep`'s `pcurve_cache` (`crates/geom-brep/src/pcurve_cache.rs`, its `zero` closure);
- `topo::boolean::edge_join`'s `carried_far` and its sibling reads (`crates/topo/src/boolean/edge_join.rs`).

A value moving only in slot `q` is a constant to the one-slot build seeded on `p` and not to the K-slot build seeded on `(p, q)`, so a parameter's derivative runs through a different branch depending on what it is built with; at one slot, a seeded build already selects differently from the plain build. Pinned as present behaviour by `geom-core` `dual::tests::slots::a_weight_moving_in_another_slot_changes_the_basis_a_k_slot_build_takes`; fixing this row changes it.

## Against the design

geom-core README, DL5.3: "**A selection** (a side, a sign, a count, which of two constructions is built). This is a decision, and a dual takes it on its value alone (DL1)." The read on the tangent has a reason the fix must keep: a weight that moves is not a constant of the derivative's function, so the polynomial shortcut drops the weight's tangent. DL5.3's shape is a selection on the value whose chosen branch carries the tangent, which no row has decided for these readers.
