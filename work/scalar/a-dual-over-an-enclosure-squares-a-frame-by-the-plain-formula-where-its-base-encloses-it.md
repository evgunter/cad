---
id: a-dual-over-an-enclosure-squares-a-frame-by-the-plain-formula-where-its-base-encloses-it
kind: issue
title: A dual over an enclosure squares a frame by the plain formula where Interval encloses it, so its value channel is not the Interval build
status: open
opened: 2026-12-12
priority: P1
---


## Finding

DUAL-DESIGN DL1 (`docs/DUAL-DESIGN.md`) says: "a `Dual<T>` is the tangent bundle of the `T` build — its value channel IS the plain-`T` run bit-identically". At `T = Interval` it is not.

`Real::square_frame`, `Real::enclose_unit` and `Real::enclose_rotation` (`crates/geom-core/src/real.rs`, the defaults) answer `None` at every scalar but `Interval`, which overrides them with the centered form (`crates/geom-core/src/interval.rs`). `Dual<Interval>` takes the defaults (`crates/geom-core/src/dual.rs`'s `impl Real for Dual<T>`), so it squares a frame by the plain formula on its value channel, and its value channel holds a wider enclosure than the `Interval` build.

**Witness**: a D-profile rod filleted on one crease (`sweep::test_support::rod_d_profile_at`, `rod_creases`, `sweep::blend::fillet_edges`), built at `Dual<Interval>` and at `Interval`. Copied out to `Interval` (`topo::copy_out::copied_out`), the dual body's copy differs from the `Interval` build's own copy in 2 edges (description, carrier, params, turn) and 2 rows.

**Cause, confirmed by a probe** (BOXFINISH body-scalar-map, not committed): `Dual<T>::square_frame` answering through `T::square_frame` on the value channel, with a constant tangent, makes the two equal on every field. Without it they differ.

**The row that pins it**: `sweep`'s `review_copy_out_differential::curved_bodies_with_live_tangents_copy_out_at_dual_interval` holds the filleted rod to finish only (`Held::Finished`). It goes red the day the two agree, to be held to equality then.

## The question

How a dual over an enclosure should answer the three doors. On the value channel, what does the tangent of a squared frame become? The probe gave it zero, which is no derivative. Or is DL1's sentence restricted to point bases?
