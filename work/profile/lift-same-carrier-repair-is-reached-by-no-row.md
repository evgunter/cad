---
id: lift-same-carrier-repair-is-reached-by-no-row
kind: issue
title: the lift's same-carrier repair and LiftRefusal::SameCarrierClose are reached by no row once the lift reads the derived tangent set
status: open
opened: 2026-10-09
priority: P3
cost: E
---

Found by stage 4 G (`tangent-joints-are-derived`). The lift
(`crates/profile/src/lift.rs`) now reads a source loop's tangent
junctions as validation derives them (`validate::table_tangent_joints`),
and every zero-turn joint is one, a same-carrier continuation included.
So `chain_form` spells every cocircular and collinear joint with a
continuation verb up front, and the census rows that used to reach the
repair now lift without it: `lift_census.rs`'s `unequal_split` (which
pinned `LiftRefusal::SameCarrierClose { joint: 2 }`) lifts value-equal,
and `collinear_run` (which pinned the driver's wall) lifts bit for bit.

What is left reaching `repair_same_carrier` and `SameCarrierClose` is a
junction the driver's turn band calls zero-turn (`JunctionTangent`,
`sin φ · arm`) while validation's carrier band reads it transversal —
two bands over different margins, so the window may be empty or may be
a sliver; no row exhibits either. Measure it: build the boundary case
(a line→arc or arc→arc junction swept across both bands) and either pin
the row that reaches the repair, or delete the repair, the variant and
`is_carrier_continuation`.

Two more facts for whoever takes it, read off the code and not run:

- `repair_same_carrier`'s `_ => Ok(program)` arm drops no case of an arc
  that closes with a declared seam. `chain_form` writes
  `Target::StartArriving` only where `is_tangent[rotation]` holds, and
  `rotation` is the first joint that is not tangent, so then every joint
  is tangent and the closing arc is written `ArcData::End`, never
  `ArcData::Center`.
- Where the repair does run, it cannot produce a lift. It acts on an
  `ArcData::Center` leg with a junction before it, and `chain_form`
  writes one only at a joint outside the derived tangent set. The repair
  puts `Tangent` before the leg, which constructs that joint. `compare`
  requires the replay's constructed joints to equal the source's derived
  set, so `lift_checked` answers `Mismatch`, "a defect in this tool",
  where the unrepaired program would have answered `ReplayRefused` with
  the driver's own words. This argues for deleting it even if the window
  between the two bands holds a case.

## Re-homed at PATHS's close (2026-10-21)

Moved from `work/paths/` to PROFILETAIL (`work/profiletail/`) when PATHS closed. PATHS's live rows went to four programs opened at this close and cut along the priority seam (PROFILE, PROFILEREST, PROFILETAIL, PROFILEPROSE; `docs/doc-ledger/paths-leaves-the-tracker.md`). The item's id, content and history are unchanged.

Moved from PROFILETAIL to PROFILE on 2026-11-20, by `git mv`, when PROFILETAIL merged into PROFILE: PROFILETAIL held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one PROFILE carries.
