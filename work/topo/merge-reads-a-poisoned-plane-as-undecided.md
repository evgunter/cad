---
id: merge-reads-a-poisoned-plane-as-undecided
kind: issue
title: topo: merge_coplanar_faces reads a plane face whose normal or offset is not finite as an undecided escalation, with its own door as the lever
status: open
opened: 2026-12-06
---


(TOPO, found by the sweep of `topo/unreadable-norm-is-poison`, which
fixed the same reading at the Boolean's maximal-faces gate.)

## What

`Body::merge_coplanar_faces` (`crates/topo/src/merge_faces.rs`) enters
on tier 2, so a plane face whose stored normal is NaN or infinite
reaches the plane ladder (`oriented_plane_eq` in `continues`). Its
parallelism margin reads invalid and the ladder escalates on
`PlaneRung::Parallel`. `carrier_refusal` maps that to
`MergeCoplanarError::Escalated { decision: MergeDecision::Neighbours(Parallel), .. }`,
which ends as "whether the two faces either side of an edge lie on
one plane is undecided: margin is invalid … Recourse: merge the two
faces into one (merge_coplanar_faces), or tilt one …; an unreadable
margin may indicate a kernel bug worth reporting". The text misstates
the case three ways:

- the normal is decided not finite, so nothing is undecided;
- the lever names the door that just refused;
- the datum is the caller's body at rest, so the defect is the
  kernel's *or the file's*, not only the kernel's.

The same `carrier_refusal` flattens `CoincidenceMeasure::Unreadable`
(an infinite plane offset) into `MergeDecision::NeighbourCoincidence`
through `coincidence.reported()`, the same reading for the offset.

The merge already refuses poison for one kind:
`MergeKind::of` sends a non-finite Nurbs net to
`MergeCoplanarError::PoisonedSurfaceDescription` before any group
forms. A plane's frame is not screened there.

Tier 3's check 12 (`validate::mergeable_at_rest_errors`) reads the
same `unmerged_pairs`, so it meets the same escalation; whether it
lists it beside `PoisonedSurfaceDatum` was not checked.

## Fix shape

Screen every described surface's datums at `MergeKind::of`
(`validate::poisoned_datums` already reads them), so a poisoned plane
refuses as the net does, before any group forms, and widen
`PoisonedSurfaceDescription`'s text, which today names a Nurbs net
only. Alternatively, split the invalid margin in `carrier_refusal` the
way the Boolean's gate does (`reduce.rs` `gate_maximal_faces`, the
`is_invalid()` arm). Pin the text with a row on a NaN-normal half of
a split brick top (`boolean::refusal_routes` `top_split_redescribed`
builds one).
