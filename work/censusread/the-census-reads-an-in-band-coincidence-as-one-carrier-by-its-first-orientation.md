---
id: the-census-reads-an-in-band-coincidence-as-one-carrier-by-its-first-orientation
kind: issue
title: census::one_carrier folds an undecided coincidence into Same by the orientation the ladder decided first, and pair_contact classes a declared pair as an area on it
status: closed
opened: 2026-11-30
closed: 2026-12-24
---


Found by ONEROUND's unit `a-whole-face-verdict-is-minted-only-from-the-face`, sweeping the readers of the face-pair door.

`crates/topo/src/census.rs`, `one_carrier` (the private `enum OneCarrier`): beside `Ok(CarrierRelation::SameOpposite)` and `Ok(CarrierRelation::SameOriented)` it matches `Err(CarrierEqError::Undecided { relation, .. })` into the same `OneCarrier::Same { aligned }` arm. `Undecided` is the door's refusal: the ladder decided the carriers' data one carrier and the pair's displacement over the extent is in the band (`geom_brep::carrier_eq::pair_door_reading`). So a pair the door refused reads here as one carrier, by the orientation the ladder decided first.

Readers: `pair_contact` classes a declared pair `PairContact::Area { aligned }` on it, and the crossing-backing pass reads `OppositeSides` / `SameSide` from it. Both are findings and confirmations; neither keeps, drops or merges a face, which is why the unit left it: the type it introduced (`topo::boolean::SameCarrier`) is taken by what acts on a face, and this fold never holds one (it reads `carrier_pair_relation`, a bare relation).

Wanted: say whether an in-band coincidence is an area contact for the census's purposes, in the function's doc, or route `Undecided` to `OneCarrier::Unread` as every other refusal is.

## Closed (2026-12-24, tracker clean-up): fixed

The row asked for the reading to be stated or routed to `Unread`, and `census.rs` now does both. `OneCarrier::Same`'s doc says that a coincidence left undecided inside the band reads there by the orientation decided first, and `one_carrier` answers `Unread` with the escalation where the reading spans past the band.
