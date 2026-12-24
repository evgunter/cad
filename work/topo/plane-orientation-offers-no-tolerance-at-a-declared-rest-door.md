---
id: plane-orientation-offers-no-tolerance-at-a-declared-rest-door
kind: issue
title: topo: the plane orientation rung offers no tolerance at a declared Rest door, where a smaller one would pass, because the decision carries no read
status: closed
opened: 2026-09-30
closed: 2026-12-24
priority: P4
cost: E
---


(TOPO, PR 3513's fourth fix pass: a withdrawal's residue.)

## What

`BooleanDecision::PlaneOrientation` (the plane ladder's orientation
rung: whether two coincident planes face the same way, the normals'
cosine at the door's arm) ends on the corner's lever alone
(`LeverPass::ByArm`, `BooleanDecision::ending` in
`crates/topo/src/boolean/refusal_routes.rs`). Its offer was withdrawn
because the offset rung asks next, and an undeclared coincident pair
refuses there at every tolerance: executed in
`boolean::refusal_routes::offer_rows`' `planes_facing_at_a_short_arm`
(re-run just below the value its margin gives, the same raise refuses
`UndeclaredCoincidence`).

At a declared `Rest` door (`PlaneDoor::OnPair(Spent(Rest))`, the
declared rung that bridges an in-band residue) a smaller tolerance
that decides the orientation would go on to the bridge, so the offer
there is likely true. The decision carries no read, so it cannot tell
the two doors apart and offers the tolerance at neither. D4 ¶1 (i)
permits that; it does not require it. Not executed at the declared
door: this row's first step is the case that would show it.

## Repair shape

Carry the door's read on the decision (`PlaneOrientation(DeclarationRead)`,
as `Coincidence` does, from the `PlaneDoor` `plane_identity` already
receives), end the declared-`Rest` read sized from `CORNER_SENSE`, and
add a case to `offer_rows` that raises it through
`verify_declared_contacts` and executes the offer.

## Re-pointed from the D10 hold (2026-10-08)

Waits on `intent-stage4-is-built`, not on the whole program: the repair carries DeclarationRead/PlaneDoor::OnPair(Spent(Rest)) on the decision; that declared-Rest door retires at stage 4. (INTENT's re-homing of the parked rows, `work/intent/log.md`.)

## Re-homed at TOPO's cut (2026-10-11)

Moved from TOPO to TOPOTAIL when TOPO dropped to P2 and split on its priority seam (`work/topotail/log.md`). TOPO kept the Euler surgery doors; this row is a torn-record, refusal-recourse or code-hygiene row, or a parked boolean or placement row.

## Released by stage 4 F (2026-10-11)

Stage 4 F (`declared-pairs-retire`) retired every boolean declaration: no author can declare a pair, the glue is what the margins decide, and the declare offer, the flush detector and the carried declarations are gone. What this row waited on has fired; re-read it against that tree.

- 2026-11-02 — moved from TOPOTAIL to TOPO by `git mv` when TOPOTAIL merged into TOPO, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and TOPOTAIL had fallen far under it).

## Closed (2026-12-24, tracker clean-up): moot

Stage 4 F retired the declared `Rest` door this row is about. `PlaneOrientation`, `PlaneDoor` and `LeverPass` are gone from `crates/topo/src`.
