---
id: check-9-drops-the-one-circle-escalation
kind: issue
title: topo: check 9's two-circle arm discards loop_circle's escalation, so ContainDecision::OneCircle's ending has no reader
status: closed
opened: 2026-10-08
closed: 2026-12-24
priority: P3
cost: M
parent: check-9-reads-ring-against-outer-through-the-plane-instance
---


(CONTACT-10 fix pass, `contact/10-contain-endings`; the rule is D4 ¶1
(i) in `docs/DESIGN.md`.)

## What

`contain::loop_circle`'s one-circle question
(`bool_face_disc_carrier`) escalates as `ContainError::Escalated
{ decision: Some(ContainDecision::OneCircle), .. }`. CONTACT-10 gives
that decision an ending: sized, "gap between circles", `AnySign`. The
ending has no reader yet.

Its one caller, `validate::ring_outer_meeting`'s arm 4
(`crates/topo/src/validate.rs`, ~:7705, "Arm 4: two whole circles"),
matches `(Ok(Some(o)), Ok(Some(r)))` and lets an `Err` fall through to
arm 5, the edge-pair meeting. So an in-band one-circle reading is never
reported; arm 5 reads the pair edge by edge instead.

## Repair shape

Decide whether an escalated one-circle reading may fall through. If arm
5's edge-pair reading is sound on two arcs of nearly one circle, keep
the fall-through, and say so at the arm. That leaves `OneCircle`'s
ending for a future reader.

Otherwise surface it as `RingOuterVerdict::Escalated`. That reports
pairs which today read through arm 5, so it moves check 9's verdicts and
belongs to check 9's owner. It was not contained in CONTACT-10.

Moved from RESTWORD to RESTFRONT on 2026-11-20, by `git mv`, when RESTWORD merged into RESTFRONT: RESTWORD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one RESTFRONT carries.

## Claimed by PLANAR (2026-11-22)

Moved from RESTFRONT by `git mv` when PROFILE cut Ev's plane ruling (PR 7290)
into PLANAR's units (`work/planar/plan.md`). Its fix is part of
`check-9-reads-ring-against-outer-through-the-plane-instance` (`parent:`), which closes it; build nothing for it on its own.

## Closed (2026-12-24, tracker clean-up): merged into `check-9-reads-ring-against-outer-through-the-plane-instance`

The arm this row is about is deleted by that unit, which already names this case in its body. The note above says to build nothing for it on its own.
