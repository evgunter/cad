---
id: a-finish-handed-fewer-records-than-its-contacts-owe-passes-the-subset
kind: issue
title: Built::recording lets a caller hand the finish fewer records than the body's contacts owe, and the finish passes the subset
status: open
opened: 2026-12-15
priority: P2
cost: M
refs: [a-recorded-tangency-past-the-certifiers-set-is-held-on-its-citation, the-gate-has-no-tie-reading-for-two-faces-against-each-other-inside-a-solid]
---

## Finding

A finish confirms only the records it is handed. `Built::recording` (`crates/topo/src/finish.rs:102`) is public, and through it a caller can hand a body's finish a subset of the records its contacts owe. The finish then passes the body. This is an API-contract question in the family of `work/heldrecords/a-recorded-tangency-past-the-certifiers-set-is-held-on-its-citation.md`: what a finish may take on a caller's word.

The case (the gate lane's check, orchestrator 2026-12-15): the plate ∪ rod union of `face_face_touch.rs` (`:157`).

- The door finds both cap touches. `u` holds the edge–face records (19v1, 5v1) and (20v1, 5v1), the rod's cap circles touching the plate's face `y = 2`, and the face–face touch line.
- `keeping(&u.body, face_face(u.contacts()))` hands the finish the face–face record alone, through `Built::recording`, and the finish passes. The tier-3′ confirmation direction reads only the records it is handed (`census::confirm_only`, `crates/topo/src/census/confirm_only.rs:31-36`; ratified: "it searches for no meeting"), and it never pairs faces of two solids.

**No census miss.** The census does not fail to find the touches: no reading is asked to. Main behaves the same as the gate.

**Beside it.** Tier 3′ answers `CensusUndecidable` for the plate's face 5v1 against the rod's 7v1 and 8v1 (a plane against a cylinder between two solids) with any record set.

## Next

Decide what a finish may take on a caller's word: whether `Built::recording` stays public, or the finish checks what the records it is handed leave out.
