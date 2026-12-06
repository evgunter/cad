---
id: boolean-unreadable-norm-ends-as-a-kernel-defect
kind: issue
title: topo: an unreadable plane norm at the Boolean ends as a kernel defect, not as the operand's at-rest poison
status: closed
opened: 2026-10-03
priority: P1
cost: E
branch: topo/unreadable-norm-is-poison
pr: 8526
closed: 2026-12-06
---


(TOPO, filed by the PR 3974 fix pass, review MINOR-2.)

## What

A plane norm the carrier ladder cannot read (`plane_eq::unreadable_norm`,
`PlaneRung::Norm`) is a stored operand face whose normal is not finite:
poison read at rest. The Boolean routes it through
`BooleanDecision::of_plane_rung` (`refusal_routes.rs`, ~:1404) to
`SelfCheck::Normals`, which `BooleanDecision::ending` ends as
`Unsized::Defect`: `KERNEL_DEFECT_ENDING`, under the lead "whether the
normals of two faces can be read is undecided".

Both halves misstate the case, as they did for the offset datum before PR
3974:

- a NaN normal is decided not finite, not undecided;
- the face is an operand's, so the ending is the kernel's *or the file's*
  (`KERNEL_OR_FILE_DEFECT_ENDING`), as tier 3's
  `ValidationError::PoisonedSurfaceDatum` (`validate.rs`) ends the same
  datum and `BooleanError::VolumeCorrupt` ends an operand.

## Fix

Give it the route the offset datum took in PR 3974:
`BooleanError::PoisonedCarrierDatum` (or that variant widened to name which
datum), reached from the plane rung's door rather than through
`SelfCheck`. Pin the text with a row, as
`flush::rows::an_undeclared_coincidence_on_a_poisoned_offset_says_it_is_poisoned`
does for the offset. The flush detector already sends `PlaneRung::Norm` to
`FlushRefusal::PairUnreadable` (`flush.rs` `pair_finding`).

## Released from the D10 hold (2026-10-08)

Nothing D10 changes gates this row, so it is open: a NaN plane normal is operand poison routed PlaneRung::Norm → SelfCheck::Normals (refusal_routes.rs); the plane ladder and poison endings survive D10, no declaration involved. (INTENT's re-homing of the parked rows, `work/intent/log.md`.)

## Re-homed at TOPO's cut (2026-10-11)

Moved from TOPO to TOPOTAIL when TOPO dropped to P2 and split on its priority seam (`work/topotail/log.md`). TOPO kept the Euler surgery doors; this row is a torn-record, refusal-recourse or code-hygiene row, or a parked boolean or placement row.

- 2026-11-02 — moved from TOPOTAIL to TOPO by `git mv` when TOPOTAIL merged into TOPO, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and TOPOTAIL had fallen far under it).

## Closed (2026-12-06, PR 8526)

The premise above was out of date by the time the row was worked.
On 2026-11-13 (`7d7d933ec3`, `9b5482cc03`) `PlaneRung::Norm` was
redefined. It is now a parallelism margin decided definitely
*negative*, which only a negative lever arm gives
(`plane_eq::unreadable_norm`, minted by the funnel's
`gate_rejection`). No caller's extent reads negative, so it is the
kernel's own defect. Its route `of_plane_rung` → `SelfCheck::Normals`
→ `KERNEL_DEFECT_ENDING` is right, and it was kept.

An operand's NaN plane normal arrives on the **Parallel** rung as an
invalid margin. At `reduce.rs` `gate_maximal_faces` it ended as
`Neighbours(Parallel)`: "undecided", the gate's lever, and a
kernel-only note. PR 8526 refuses it there as
`BooleanError::PoisonedCarrierDatum`. The variant now carries a
`PoisonedDatum` (`Normal` or `Coincidence`) and says which operand's
faces it compared. The texts of the normal and offset rows are pinned
by `refusal_routes` `the_maximal_faces_gate_refuses_a_poisoned_neighbour_normal_as_poison`
and `…_an_infinite_neighbour_offset_as_poison`. `flush.rs` and its
rows no longer exist. The merge door's sibling is
`merge-reads-a-poisoned-plane-as-undecided`.
