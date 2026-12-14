---
id: revolve-decided-axis-refusals-drop-their-margin
kind: issue
title: revolve: ArcCrossesAxis and ApexEndOffSheet are raised from a decided classification and carry no margin
status: open
opened: 2026-12-09
priority: P3
cost: E
---

(VERDICT implementer, from `verdict/blend-payloads`' sweep for refusals
raised from a decided classification that drop the margin they
classified; the sweep's sibling-crate pass over `crates/sweep/src`.)

## What

Two revolve refusals are raised on a definite sign of an axis-clearance
decision and carry only the segment's indices:

- `crates/sweep/src/revolve/axis.rs` `classify_segment` (its arc arm):
  `ClearanceDecision::ArcInterior` decided
  non-positive returns `RevolveError::ArcCrossesAxis { loop_index,
  segment_index }`. The margin — how far the arc's interior dips past
  the axis, metered at the arc's radius — is dropped, so the caller
  cannot tell a dip of a few ulps (a profile drawn tangent to the axis
  and rounded across it) from an arc that really crosses.
- `crates/sweep/src/revolve/axis.rs` `sheet_major` (its `holds` closure):
  `ClearanceDecision::ApexEnd` decided nonzero at both candidate
  majors returns `RevolveError::ApexEndOffSheet { loop_index,
  segment_index }`, again without the off-apex distance either reading
  decided.

The escalated twins (`RevolveError::SliverAxisClearance`) carry the
`Indeterminate` whole, so the definite arms are the only ones mute.

## Census, not defects

`crates/sweep/src/revolve/tube.rs` `TubeError::NonpositiveWall`,
`WallExceedsRadius` and `WallGapCollapsed` are raised on decided
`Zero | Negative` signs of `TubeDecision::{Wall, WallBore, WallGap}` and
carry the band's floor `eps` rather than the margin. Their docs argue
it (the door is `T: Decide`, so it has no `f64` door out of a `T`);
`classify_reported`'s `Decided::margin` is a `MarginDiag` under
`T: Decide` alone, so that argument no longer binds, and whoever next
opens `tube.rs` should re-weigh it.

## Repair shape

Decide with the reporting form, and carry a classified margin (the
blend's `ClassifiedMargin` shape, or revolve's own) on both variants;
pin it with a profile whose arc dips definitely across the axis.
