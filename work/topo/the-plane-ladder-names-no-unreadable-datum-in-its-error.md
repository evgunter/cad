---
id: the-plane-ladder-names-no-unreadable-datum-in-its-error
kind: issue
title: The plane ladder's CarrierEqError carries an unreadable stored datum as a bare Escalated, so each of 19 consumers must split operand poison inline
status: open
opened: 2026-12-06
priority: P3
cost: M
---


Filed by the TOPO orchestrator from PR 8526's review (S1/S2) and fix pass, 2026-12-06.

Operand poison read off the plane ladder has two spellings at the Boolean's gate. The offset's is a type (`CoincidenceMeasure::Unreadable`, one helper). The normal's is an inline `if diag.margin.is_invalid()` on `CarrierEqError::Escalated` in `reduce.rs` `gate_maximal_faces`, which discards the rung. Its comment ("a margin the plane ladder cannot read is a normal that is not finite") holds only because `pair_extent` screened the arm three calls away, and only at f64. At `Interval`, `sign_within` returns INVALID for any uncertified enclosure, so a Trv-decorated stored normal would also read as "not finite" (the reviewer could not settle whether one can arise).

The ladder (`geom_brep::CarrierEqError`, `crates/geom-brep/src/carrier_eq.rs`, `plane_eq.rs`) knows which reading was unreadable and why. Wanted: it says so in its result type, so that each consumer cannot forget the split. The PR 8526 fix pass measured 19 `CarrierEqError::Escalated` match sites across 16 files (geom-brep `carrier_eq.rs`, `plane_eq.rs`, `lib.rs`; topo `carrier_pair.rs`, `census.rs`, `merge_faces.rs`, `reduce.rs`, `contact_verify.rs`, `refusal_routes.rs`, `carrier_ladder_rows.rs`, `verdict.rs`, `mod.rs`, `offer_rows.rs`; three topo test files), and declined it as larger than that unit.

`merge-reads-a-poisoned-plane-as-undecided` builds on this route. `carrier_eq.rs` is HONEONE's and TANG's ground too: announce the seam.
