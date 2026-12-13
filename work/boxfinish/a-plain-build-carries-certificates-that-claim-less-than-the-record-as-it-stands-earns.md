---
id: a-plain-build-carries-certificates-that-claim-less-than-the-record-as-it-stands-earns
kind: issue
title: A plain build carries edge and row certificates that claim a smaller residual than the record as it stands earns, and a row's carried envelope pads a measured volume
status: open
opened: 2026-12-06
priority: P3
cost: M
---


## Finding

Found by the body-scalar-map unit's copy-out (`topo::copy_out`). A copy earns every certificate for the record as it stands. Held against the plain body it came from, it shows that a plain build *carries* certificates from the certification that first made them:

- `topo::transform`'s `map_isometry` carries "every certificate as data", rows included (a proper motion leaves them as found).
- `EdgeCurve::try_with_remapped_surfaces` (`crates/geom-brep/src/certify.rs`) carries the locus verbatim. Partframes holds that one: `work/partframes/a-remapped-edge-keeps-a-locus-certificate-over-its-pair-in-the-old-order.md`.

## Counts

Source: a local hook on `evaluate_recorded`, over the 28 dual test files and the editor-core lib rows: 671 record builds, 5660 node bodies, 417 differing.

| Field | Occurrences | Distinct (document, key) | Breakdown |
|---|---|---|---|
| Edge certificate `max_residual` | 2144 | 180 | carried SMALLER than re-earned at 146 (1452 occurrences); larger at 34. Largest gap: carried 0.0 against earned 7.1e-15, an `Intersection` edge in `intent_s3_c_mates`. |
| Edge locus | 6690 | 528 | plain carries none where the copy derives one: 521 (6420 occurrences). Pair reversed: 7 (270 occurrences). |
| Row certificate | 840 | 52 | carried `max_residual` or envelope smaller at 40 (660). The envelope alone is smaller in 330 occurrences, e.g. carried 0.0 against earned 3.2e-17. |

All of these are at rounding scale, eight or more orders of magnitude inside the band.

## What reads them at rest

- **Tier 3 check 2 never reads a stored edge certificate.** It re-certifies every edge through `AtRestPolicy::reattach_edge` and discards the result (`validate.rs`, check 2). A locus whose pair is reversed is not read there (`LocusCertificate::reads` is order-sensitive): the limbs are derived again. On a plain body the gate therefore RE-DERIVES, and passes or refuses on the re-derived certificate.
- **No production reader of an edge's stored `Certificate` was found.** A grep for `.certificate()` across `topo`, `geom-brep`, `sweep`, `editor-core` and `mesh` turns up tests and `Debug` renders only.
- **A row's stored envelope IS read in production**:
  - `topo/src/props/quad_lane.rs`: `boundary_defect += len * envelope`, the pad of a measured volume's boundary defect.
  - `topo/src/clearance.rs`'s `measured_allowance`: `widest.max(row.certificate().envelope)` into a `RowAllowance`.

  A carried envelope smaller than the record's own under-pads those by rounding.

## Why a plain edge holds no locus where its copy derives one

521 of the 528 differing loci are this case. A rigid move maps every edge through `EdgeCurve::carried` (`crates/geom-brep/src/certify.rs`; `topo`'s `map_isometry` is its one caller). That door carries the certificate and the turn, and sets the locus to `None`. The locus's support names the pre-move carrier and pair, which no read of the moved edge would accept (`LocusCertificate::reads` compares the support). The copy derives the locus for the edge as it stands.

Neither side is missing a claim. A locus is check 6's record kept so that a later re-certification can read it rather than derive it again. Check 6 derives it where none is held, so the plain build pays that derivation at its next re-certification, and the copy pays it at copy-out. Only the remaining 7 (a remap that reverses the pair) hold a locus no read accepts; partframes holds that row.

## The question

Is a carried row envelope that under-states the record as it stands a soundness hole in the quadrature's enclosure (at rounding scale)? Or does every consumer already absorb it in its own rounding charge? Settle by reading `quad_lane`'s pad argument. If it does not absorb it, the moves that carry rows re-earn their envelopes, or the pad charges for the carry.
