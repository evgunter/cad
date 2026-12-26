---
id: a-public-mev-door-hands-the-callers-point-to-certification-unchecked
kind: issue
title: topo's public mev doors hand the caller's point to certification unchecked, so a non-finite point ends as a kernel defect
status: open
opened: 2026-11-30
priority: P3
cost: E
---


Found by the second delta review of PR 7272 (`oneround/box-certify-ask`, finding E4), on head `1e656c82`; filed by that unit's lane, not fixed there.

## What

`Construct::mev` and `Construct::mev_line` (`crates/topo/src/construction.rs:209`, `:236`), which forward to `Body::mev` / `Body::mev_line` (`crates/topo/src/euler.rs:2260`, `:2299`), take the caller's `point: Point3<T>` and hand it, unchecked, as an end of the new edge to certification (`policy_lane::certifying_attach`, then geom-brep's `EdgeCurve::certify`). A point that is not a finite number then has no cover, and certification's session-box ask refuses it as `SessionBoxUncovered { why: Ends }`, whose ending at a build door is the kernel's defect ending ("this is a kernel defect; report it").

PR 7272 argues at `geom-brep/src/certify.rs` `own_ending` (the comment beginning "A stored-data fault reads the door's defect culprit") that a build door cannot tell a non-finite point its caller passed from one an operation constructed and handed it, and pins that with `a_non_finite_end_is_the_doors_defect_wherever_it_came_from`. The review's reading: that is true of geom-brep's five certification doors, which receive points from every operation, but not of `mev` one level up. There the point is the caller's own argument, and the door could tell: a check of the point at entry would refuse the caller's input typed, with the caller's recourse, before any certification runs.

## Owed

Decide whether topo's public construction doors check the points they are handed (a finite-point precondition with its own typed refusal, as `mev`'s other preconditions are), so that a caller's NaN is the caller's refusal and the kernel-defect ending is left to points the kernel made. Every public door that takes a point (`mev`, `mev_line`, and any other `Construct` door with a `Point3` argument) is in scope. Nothing in PR 7272 depends on it.

**2026-12-24, tracker clean-up:** banded P3, E: library usability.
