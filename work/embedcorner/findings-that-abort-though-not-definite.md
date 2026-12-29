---
id: findings-that-abort-though-not-definite
kind: issue
title: a finding at rest whose words offer a way through but whose payload mixes classes aborts until a field says which class it is
status: open
opened: 2026-12-05
priority: P3
cost: M
---


Filed 2026-12-05 by the EMBEDCORNER gate-standing lane, from both reviews of PR 8269 (R1 claim 9 and S-list; R2 S12, `review/gate-standing.md` on `embedcorner/review-gate-standing-1` and `-2`).

## Finding

PR 8269 makes a finding at rest stand as its ending reads (`ValidationError::refusal`, `crates/topo/src/validate.rs`), and its agreement row `finish::standing_tests::a_finding_stands_as_its_ending_reads` (`crates/topo/src/finish.rs`) holds both ways: a defect ending aborts, and one offering a way through stands typed, except where listed. Its list `NOT_SPLIT` names the payloads that still abort though their words offer a way through, because the payload mixes classes and carries which one only in its words:

- `ValidationError::CensusUndecidable { reason: Undecidable::MayOverlap }` (`validate.rs`, the `CensusUndecidable` arm of `refusal`): a pair the census could not examine, or a broken part it could not walk; which one is in the words alone.
- `ChartRegionError::ShortLoop` (`validate.rs:4703`, `classify_chart_region`): "split the boundary's edges so it has three or more", a lever, beside a collapsed loop at a periodic wrap that is not built (row 2).
- `ValidationError::MergeUndecidedAtRest` over every `BooleanMerge` arm but `Escalated` and `KeptBoundaryOffFace` (`validate.rs`, the `MergeUndecidedAtRest` arm, listed arm by arm): among them `Pcurve`, the merge's row completion worded as the merge's over a mint refusal of any class, and `KeptBoundaryMixed`, stations mixed past first order or none read. Each ends in the merge's own words, which mix limits and kernel faults; `BooleanError::Merge` stands `Aborts` for the same reason.

Each aborts a Boolean whose result carries it, where a caller might have been offered the move or the limit its words name.

## Not sampled: the two `Ray` arms

`ValidationError::OrientationUndecided { reading: OrientationUnread::Ray(_) }` and `ValidationError::ShellRoleUndecided { error: ShellClassifyError::Ray { .. } }` are read by no agreement row. Their samples were dropped because `scripts/gates/engine-leaves.sh` reads any `::Ray` path as the splitting engine's `LoopDecision::Ray` (`crates/topo/src/splitting/containment.rs:183`), an over-count its counter states; raising the pin to admit them is not a lane's call. (2026-12-27: that gate is deleted, so both can be sampled.)

- `OrientationUndecided{Ray}` stands as `PointInSolidError::refusal` (`crates/topo/src/solid_contain.rs:520`), the solid door's ladder standing, while its words render the solid door's reading at a build (`validate.rs`, `OrientationUnread::Ray`'s `Display`).
- `ShellRoleUndecided{Ray}` has the same shape. `ShellClassifyError::arm()` is `None` for `Ray` (`crates/topo/src/props.rs`), so it has no `end()`; its words are the solid door's reading at a build (`validate.rs`, `ShellRoleUndecided`'s `Display`, the `Some((at, None))` arm), and its standing is `PointInSolidError::refusal` (`validate.rs`, `shell_role_standing`, `S::Ray { source, .. } => source.refusal()`).
- So these are **two** findings whose standing is a ladder standing beside at-build words, not read off their words at rest. The gap was avoidable: a constructor outside `test_support_samples.rs` would not have met the counter (corrected 2026-12-09 from PR 8269's re-review, m5).
- The nearest sample is the containment door's `ContainError::Curved(PointInSolidError::RayExhausted)` (`test_support_samples::contain_errors`), which reads `classify_point_in_solid`, not `PointInSolidError::refusal`. Both read `RayExhausted` as `InBand`, but no sample reads `refusal()`'s arms through a finding, so the two can part on another `PointInSolidError` arm unseen.

Fix: sample both arms over every `PointInSolidError` arm (spelled so the counter does not misread them, or with the counter taught that `crate::OrientationUnread::Ray` is the root's), and make `OrientationUndecided{Ray}` read the same at-rest classifier its words should.

## Fix

For each, a field (or a split variant) that says which class the finding is, read by its standing and its words alike through one `geom_brep::recourse::End`, then drop the entry from `NOT_SPLIT`. The merge's arms are the largest share: `BooleanMerge` gains its own `end()` (as `JoinUndecided`, `TieRefused` and the payload doors have), and both `MergeUndecidedAtRest` and `BooleanError::Merge` delegate to it.
