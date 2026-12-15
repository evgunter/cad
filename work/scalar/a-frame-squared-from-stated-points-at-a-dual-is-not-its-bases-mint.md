---
id: a-frame-squared-from-stated-points-at-a-dual-is-not-its-bases-mint
kind: issue
title: A frame squared from certified point directions at a dual squares its point boxes, where its base mints at f64 and reads the mint in
status: open
opened: 2026-12-13
priority: P2
parent: from-computed-claims-a-zero-tangent-at-a-dual
---

## Finding

DUAL-DESIGN DL1 (`docs/DUAL-DESIGN.md`) says "a `Dual<T>` is the tangent bundle of the `T` build — its value channel IS the plain-`T` run bit-identically". At `T = Interval` that fails for frames stated by points. Measured on PR 9137's base (`3220734c95f`) and reproduced by its review at `21dcb80d67`:

`RigidMotion::squared` with directions that are certified points differs between the two builds.
- At `Interval` it takes the stated path: `Real::stated_point` → a mint at `f64` → `Real::enclose_rotation`.
- At `Dual<Interval>`, `Real::stated_point` is the default `None`, so the squaring goes through `square_frame` on point boxes.

From `w = (0.3, −0.4, 0.86)` and `u = (0.9, 0.2, 0.1)`, all 9 entries differ, at tangent 0 and at tangent 1; the dual's entries are a few ulps wider. On boxes of half-width 1e-7 and 0.05, 0 of 9 differ, since there both builds square through `square_frame`.

`RigidMotion::squared_about_stated` and `UnitVec3::held` (`crates/geom-core/src/linalg/unit_vec.rs`) read the same way.

## Why it is not built yet

Closing it needs two things:
- `Dual::stated_point` forwarding to the base;
- a read of an `f64` frame into the dual, through `enclose_rotation` / `enclose_unit`. Their only callers, `RigidMotion::map_scalar` and `UnitVec3::map_scalar`, cross witness kinds.

"No read carries a frame into `Dual` or `Sym` from another scalar's lane" is the contract in the module docs (`linalg/rigid_motion.rs`, "Crossing scalars"). `no_read_carries_a_frame_into_a_dual_or_a_form` pins it.

A point-stated frame's tangent would also be lost through the `f64` mint. So this is a design question: does DL1 or the crossing contract give way here, and what would the tangent of a minted frame be?

## Priority

P2. PR 9137's review found no production reader that compares the two builds' frames here. The copy-out differential's bodies do not reach it. Both builds' frames are sound enclosures of the same rotation.
