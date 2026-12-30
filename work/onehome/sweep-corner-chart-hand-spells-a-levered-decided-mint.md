---
id: sweep-corner-chart-hand-spells-a-levered-decided-mint
kind: issue
title: sweep's corner_chart hand-spells a levered decided mint, which geom-core has no door for
status: open
opened: 2026-12-01
priority: P2
cost: M
refs: [curve3-circle-squares-its-callers-frame]
---

## What

`sweep::blend::arms::corner_chart` (`crates/sweep/src/blend/arms.rs:1778`) mints the corner ball's frame by hand. It decides the pole `f_c·turn` and the seam's part off it, each levered at the corner's arm (`UnitVec3::levered`). It discards the seam's witness, then states the frame about the pole with `RigidMotion::squared_about_stated` (`:1802`). The comment there calls this "the same arithmetic the decided door mints by".

That is `RigidMotion::from_aim_and_reference` with the residual decided levered rather than plain. geom-core has no levered decided mint (`crates/geom-core/src/linalg/rigid_motion.rs`, the decided mints), so the sweep keeps its own copy of the door's arithmetic. The copy drifts silently if the door's construction changes, as it did in PR 8010, where the aim door came to keep its aim verbatim at a stated point. `corner_chart` has already drifted: at stated points at `Interval` its frame's `w` is the `f64` squaring's axis read by its enclosure, not the pole it holds, and a crate outside geom-core cannot keep the pole as `w` by hand.

## Shape

A levered decided mint in geom-core: `from_aim_and_reference` taking a `Lever`, deciding the residual with `UnitVec3::levered` and mapping its refusal under `OrthoAxis::V` as `corner_chart` does. `corner_chart` then calls it, and its frame is the door's bit for bit, with a row over the corner battery's feet pinning that.

## Read 2026-12-26 (nothing run)

Still so, and what the two spellings differ by is one step.
`RigidMotion::from_aim_and_reference`
(`crates/geom-core/src/linalg/rigid_motion.rs`) decides the residual, calls
`squared_about_stated`, then puts the aim back as `w` with
`axes.about_at_an_enclosure(aim)`. `corner_chart`
(`crates/sweep/src/blend/arms.rs`) stops at `squared_about_stated`, so its
comment "the same arithmetic the decided door mints by" does not hold at
stated points at an enclosure. The new door differs from
`from_aim_and_reference` only in how `Self::residual` decides.
`corner_chart` also maps `LeveredUnitError::Arm` (an arm undecided or not
positive) into `UnitVec3Error`, so the door has to answer for the arm too.

Since `oneround/stored-direction` (2026-12-26) `about_at_an_enclosure` is
gone: the aim door keeps its aim as `w` and squares `u` and `v` against it.
