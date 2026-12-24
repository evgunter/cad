---
id: merge-reads-a-poisoned-plane-as-undecided
kind: issue
title: topo: merge_coplanar_faces reads a plane face whose normal or offset is not finite as an undecided escalation, with its own door as the lever
status: open
opened: 2026-12-06
priority: P3
cost: M
---


(TOPO, found by the sweep of `topo/unreadable-norm-is-poison`, which
fixed the same reading at the Boolean's maximal-faces gate.)

## What

`Body::merge_coplanar_faces` (`crates/topo/src/merge_faces.rs`) enters
on tier 2, so a plane face whose stored normal is NaN or infinite
reaches the plane ladder (through the face-pair door,
`boolean::carrier_pair_decided`, in `Body::pair_continues`). Its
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

The poison should have one typed route. Today the offset reaches the
ladder's consumers as `CoincidenceMeasure::Unreadable`, but the normal
reaches them only as `CarrierEqError::Escalated { rung: Parallel, .. }`
with an invalid margin. PR 8526 split that inline at the Boolean's
gate (`reduce.rs` `gate_maximal_faces`, the `is_invalid()` arm). The
fix is for the plane ladder (`geom-brep` `plane_eq.rs`) to say so in
its error type, so that `carrier_refusal` and the gate both match one
variant. That change is geom-brep's, and the ladder error has 19
`Escalated` match sites in 16 files. PR 8526's fix pass left it to a
row of its own (orchestrator to file). Build this row's fix on that
route, not on a second inline `is_invalid()` split.

The datum the merge reads reaches it through `Body::pair_continues`
(the face-pair door, `boolean::carrier_pair_decided`, on every kind). The
same feed serves `unmerged_pairs`, and so check 12 and the gate.

Screening at `MergeKind::of` (`validate::poisoned_datums` reads every
datum) would also refuse a poisoned plane before any group forms, as
`PoisonedSurfaceDescription` already does for a net. That variant's
text names a Nurbs net only and would need widening.

Pin the text with a row on a NaN-normal half of a split brick top
(`boolean::refusal_routes` `top_split_redescribed` builds one).

**2026-12-24, tracker clean-up:** banded P3, M: a wrong refusal text on a damaged body, not a wrong answer. Still live: `PoisonedSurfaceDescription` screens spline nets only.
