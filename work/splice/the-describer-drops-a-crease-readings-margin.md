---
id: the-describer-drops-a-crease-readings-margin
kind: issue
title: The describer refuses a spline face's crease reading without its margin, so a seam whose turn is in the band says nothing of its size
status: open
opened: 2026-12-25
priority: P2
cost: E
---

Found by the review of PR 11012, and filed by its lane.

`geom_brep::classify_seam` refuses with `SeamEscalation::Crease`, whose
`CreaseReading` holds a margin where the band does not decide it: a point in
the band of a crease or a pole, or a closed chart's seam whose two normals'
turn is in the band. Three readers of `seam_reading` drop it:

- the booleans' describer (`crates/topo/src/boolean/ops.rs`,
  `describe_edges`) maps it to `EdgeDescribeFailure::Crease` with `cause:
  None`, so `BooleanError::EdgeUndescribed` ends in the defect ending
  (`merge_faces.rs`, `undescribed_ending`), which calls a turn in the band a
  kernel bug. The merge door words the same refusal;
- the split's (`crates/topo/src/splitting/finish.rs`,
  `describe_section_boundary`) maps it to `SplitFinishError::Undescribed`;
- the split's rule reader (`splitting/rules.rs`) maps it to
  `SplineWedge::NoNormal`.

The join (`boolean/edge_join.rs`) and the sector walk
(`BooleanError::NormalAtSplineCrease`) carry it, and rank it by
`geom_core::ladder::Refusal::of_crease`.

It is more than a line at the describer. `cause` is an attachment gate's
`EulerOpError`, which this is not; `DescribeRefusal::Undecided` carries a
`MustCarryEscalation`, whose rungs are the wedge's and whose lever ("so the
faces at that edge clearly cross or are clearly smooth") is not the move that
helps here; and `EdgeDescribeFailure` is `Copy + Eq` with no payload. So it
wants an arm of `DescribeRefusal` that holds the reading, worded and ranked at
the boolean, the merge door and the split, and a row whose wall comes back to
its seam at a turn in the band.
