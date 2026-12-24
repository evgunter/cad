---
id: a-gathered-cones-tie-is-charged-per-pair-and-a-reach-re-read-at-another-apex-widens
kind: unit
title: A gathered cone's tie: the compared apices' distance as a per-pair slack, and a reach re-read at another apex widened by placed_at
status: closed
opened: 2026-12-05
priority: P1
cost: M
blocked_on: []
branch: oneround/gathered-tie
closed: 2026-12-22
---


Cut from `the-booleans-cones-take-the-direction-picture` (part (c) of that unit's reading by the link's departure unit, 2026-12-05, accepted by the orchestrator): the tie's two acts, ruled on 2026-12-05 (`work/oneround/log.md`), after the Boolean's cones are on the picture of directions.

**The reading.** A ray on apex `q` (unit `u`, reach `r` read at `q`) against a plane through the cone's point `p` with unit normal `n`, `|q − p| ≤ g`, has truth `s·(n·u) + n·(q − p)` at the length `s` where the part both run ends. Two acts:

- **Margin, always:** the term `n·(q − p)`, at most the distance between the two apices compared (for two rays on `q₁`, `q₂`: `w·(q₁ − q₂)`, at most `|q₁ − q₂|`, which twice the tie bounds). Charged as a slack (a definite sign holds over every point within it), the distance between the apices the decision compares, derived for directions; today's `metric::Reading::tied` charges twice the cone's tie to every reading, derived from drawing a point in to a ray's real point, which a cone of directions has none of.
- **Arm, only for an extent used at an apex other than the one it was read at:** its bounds widen by the distance (`geom_brep::EdgeReach::placed_at`): `vtxfac::cone_classes`' partners at `partner.at` against the cone at `p`; `recl::resolve_edge_edge`'s fans at `points[slot]` with the cone at `points[1 − slot]`. A ray's own reach never widens.

**What it builds.** The per-pair slack needs each decision's operands to carry their apex: either `link::Dir` holds the apex it was read at, or each sector hands its apex to `Picture::{side, turn, ahead, …}`; the reading's slack is then the two apices' distance, not one per cone. The margin act's two homes (`metric`'s slack; the both-bounds door's gap, which holds a Zero to `m ± gap` where `settle_as` leaves a Zero to the band) are made one or named on `two-both-bounds-doors-and-two-edge-reaches-are-in-flight-on-two-units`.

**Estimate.** M if the slack stays per pair and the apex rides on the operand (a field on `Dir`, read where the slack is formed). X if the per-pair slack has to reach every primitive of the generic readers separately (the reading built per cone today would then be rebuilt per decision through `place`, `crossing`, `winds` and `reads_given`'s references).

**A claim the Boolean unit's review must test:** "(b) without (c) is sound: twice the tie over-charges, never under." The reading that shows it: the margin's offset is at most the distance between the apices compared, which is at most twice the tie, so a slack of twice the tie covers it; and the arm's error from reading a reach at another apex is at most the tie times a unit quantity (`|n·u| ≤ 1`), within the same slack. Where either fails (an apex farther than the tie, a reach read at a point not on the cone's keys), the unit's soundness argument does not hold.

**Acceptance.** Every decision of a gathered cone charges the distance between the apices it compares (not the cone's tie twice), every reach used at another apex is `placed_at` it, a row where the per-pair slack decides a reading twice the tie refused (and one where it must refuse), and the verdict differential against its base.

Unparked 2026-12-19: the Boolean's cones are on the picture of directions (PR 9597 merged).

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
