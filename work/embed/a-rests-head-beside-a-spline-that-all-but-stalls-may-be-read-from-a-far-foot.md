---
id: a-rests-head-beside-a-spline-that-all-but-stalls-may-be-read-from-a-far-foot
kind: issue
title: A rest's head beside a spline edge whose parametrisation all but stalls may be read from a foot that is not the nearest, and stop short
status: open
opened: 2026-12-23
priority: P3
cost: E
---

Argued from the code on PR 9856's fix pass; no body or edge that shows it
was built.

`nearest_foot` (`crates/topo/src/clearance/part_distance.rs:1466`) walks a
spline edge by `Curve3::point_walk`, cutting a piece until its reach, half
its run at the carrier's *greatest* speed, is within the head's level. Where
the parametrisation all but stalls beside the point, a long run of
parameters stays within the level and is cut into pieces far shorter than
it need be, and `FOOT_PIECES` (`part_distance.rs:1396`, 512 pieces) can be
spent there. The walk is depth first, so a nearer branch later in the span
is then never read, and the foot kept is the nearest found so far.

What it costs is a head and not a wrong answer: `farthest_from_edge`'s bound
holds for any foot in the span. A head read from another branch stops where
it leaves that branch, and its rest may then be refused in the band.

It needs both at one place: a near stall, and a second branch of the same
edge within the level (a corner at a closed spline's seam, say).

**What would settle it**: an edge with both, its head against an
independent leave, beside
`a_head_beside_a_spline_edge_reaches_its_leave_on_every_branch_and_turn`.
A reach read at the piece's own speed bound, not the whole carrier's, would
spend few pieces at a stall.
