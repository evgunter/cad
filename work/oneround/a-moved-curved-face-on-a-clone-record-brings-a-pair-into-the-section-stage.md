---
id: a-moved-curved-face-on-a-clone-record-brings-a-pair-into-the-section-stage
kind: issue
title: A curved face the glue door moves onto a clone of the kept record brings into the section stage a pair the base never meets, and the torus-waisted union refuses
status: open
opened: 2026-12-05
priority: P1
cost: M
---



Found on 2026-12-05 by the lane building `one-record-per-set-of-faces-is-built`, stage 1 (branch `oneround/one-record-rule`). It gates that unit's landing in main: `[topo.one-record.boolean]` says the door acts on each set, with no exception for curved charts, and stage 1 carries a curved interim (below).

## The body

`crates/sweep/tests/germ_torus_doors.rs`: the two torus-waisted half-dumbbells, `half(1.0, Handle::Torus)` and `half(-1.0, Handle::Torus)`. Each is a full revolve with its own torus record, R 0.8, r 0.5. Unioned, `topo::union(&a, &b, tol)`. The waists are one set, a continuation, and A's record is kept. With the glue door acting on the set (B's waist re-pointed onto A's torus description, cloned into B's arena), the union refuses:

`CurvedPairUnsupported { op: Some(Union), site: InteriorLoopGuard, operand: B, face: FaceKey(3v1), kind: Torus, other_face: FaceKey(4v1), other_kind: Plane }`

On the base (`oneround/ev-one-record-per-set` at `877b48a052`) it builds. Three rows go red with the act at the door: `the_operand_gate_admits_the_torus_and_the_pair_glues`, `the_glued_waists_pass_the_circle_rung`, `the_torus_waisted_union_builds_like_the_cylinder_control`. The cylinder control in the same file builds either way.

## What was measured

- **B's waist rims keep their kinds through the act, renamed onto the copy's key**: `Chart{3v1 → 1v3, the same Harmonic pcurve}`, `Intersection{2v1, 3v1} → {1v3, 3v3}`, `TangentIntersection{3v1, 4v1} → {1v3, 4v1}`. Nothing is restated on a pair.
- **The renaming is sound here.** Each `Chart` edge's stored 3-D curve against its chart's surface at the pcurve, the largest distance over five parameters of its span: 2.48e-16 on B at rest, 2.48e-16 with B's pcurve on A's record, and in the union's result 8.3e-17, 3.1e-17 and 2.5e-16 (base and branch alike). The pair reads `SameOriented`, both senses false: the charts agree.
- **A's and B's torus descriptions are bit-identical** (frame origin 0, axis +y, u_ref +x, ring (0.8, 0.5000000000000001)). After the act, B's waist differs from the base only in its record's key.
- **What the interior-loop guard is handed** (`topo::test_support::section_report`, Union):
  - base: (A5, B2) `Ok([Essential(F), Essential(F)])` and (A6, B3) `Ok([Essential(G), Essential(G)])`;
  - with the act at the door: those two, and (A3, B3) `Ok([])` and (A4, B3) `Err(Tangent("pt_near_tube"))`, the second of which refuses.

## Open

Why re-keying B's waist onto a value-identical record brings (A3, B3) and (A4, B3) into the section stage. (A3, B3) is the glued waist pair, which the guard exempts, so the lead is an exemption or scope test keyed on records that the re-keying defeats. Not checked.

## Interim in stage 1

`boolean::glue`'s `KeptSet::acts_at_door`: a set whose kept record is curved is not acted on at the door, and the result acts on it through the face lineage (`Seed::Deferred`, `OneRecordTokens::of_result`). This row's fix removes the predicate.
