---
id: offset-circles-representation-floor-claim-is-false-at-the-box-edge
kind: issue
title: offset_circles claims its C·u·scale representation floor is below ε for any scene the session box admits; at 1 km it is 1.4e-11 m, above CI's 1e-12 row and ε_min
status: closed
opened: 2026-10-12
closed: 2026-12-24
priority: P3
cost: M
parent: a-tangent-joint-is-a-point-of-both-curves-and-a-fillets-doors-read-its-centre
---

(Filed by the ENCL lane on `encl/eps-floor` from its sweep for text that claims a size range with no number.)

## What

`crates/profile/src/sugar.rs`, `ArcCarrier::offset_circles`'s doc ("The representation floor is deliberately NOT in the gate") ends: "Its contribution to an accepted corner is at most `C·u·scale`, which is below ε for any scene the (deferred) session box would admit."

D4 ¶4 now fixes the box at 1 km and lets ε go down to `geom_core::tolerance::EPS_MIN` ≈ 2.2e-13 m. With C = `LEVER_ULPS` = 128 and u = 2⁻⁵³, `C·u·scale` at scale 1 km is about 1.4e-11 m. That is above CI's 1e-12 row and above ε_min. The claim holds at the default ε (1e-9 m) only out to about 70 km, and at 1e-12 only out to about 70 m.

## What is owed

Decide whether an accepted corner at large scale and small ε can carry a defect above ε that the gate does not see:
- If it can, the floor belongs in the gate or the refusal.
- If it cannot, the sentence needs the argument that makes it true, with its numbers.

Either way, the sentence names a scale, not "any scene".

## Re-homed at PATHS's close (2026-10-21)

Moved from `work/paths/` to PROFILETAIL (`work/profiletail/`) when PATHS closed. PATHS's live rows went to four programs opened at this close and cut along the priority seam (PROFILE, PROFILEREST, PROFILETAIL, PROFILEPROSE; `docs/doc-ledger/paths-leaves-the-tracker.md`). The item's id, content and history are unchanged.

Moved from PROFILETAIL to PROFILE on 2026-11-20, by `git mv`, when PROFILETAIL merged into PROFILE: PROFILETAIL held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one PROFILE carries.

## The answer, measured (`oneround/fillet-centre`, PR 9017)

The sentence went with `LEVER_ULPS` and the least-lever law; the fillet's
centre is placed by `Circles` and no gate reads a representation floor.
The question it asked has a measured answer on the unit's head at
ε = 1e-12, the PR 9017 review's batteries re-run on the fix pass
(`briefs/fillet-centre-probes/` on `oneround/briefs`; r up to 1 000 m,
scenes moved up to 900 m): an accepted corner's stored fillet end stands
up to 0.8ε (structured battery) and 2.2ε (random battery) off its own
circle, and a built centre misses an offset circle by up to 34 u·s
(`s` the scene's magnitude) where the offset circles cross decidedly.
So at the box's scale and the smallest ε an accepted corner can carry a
defect of a few ε that no gate sees. Where the offset circles cross near
tangency the centre is coarser still:
`work/profile/two-offset-circles-crossing-near-tangency-place-a-fillet-centre-unread-by-any-gate.md`.

## Closed (2026-12-24, tracker clean-up): fixed

The sentence is gone from `crates/profile/src/sugar.rs`. PR 9017 answered the question by measurement, and what is left is on `work/profile/two-offset-circles-crossing-near-tangency-place-a-fillet-centre-unread-by-any-gate.md`.
