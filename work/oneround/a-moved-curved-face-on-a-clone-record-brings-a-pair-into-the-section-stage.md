---
id: a-moved-curved-face-on-a-clone-record-brings-a-pair-into-the-section-stage
kind: issue
title: A curved face the glue door moves onto a clone of the kept record brings into the section stage a pair the base never meets, and the torus-waisted union refuses
status: closed
opened: 2026-12-05
closed: 2026-12-05
priority: P1
cost: M
pr: 8330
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

## The cause, measured (2026-12-05)

With the act at the door, B's waist (face 3) is re-pointed onto the copy's key (1v3), and its four half-edges come out of the re-chart with **no stored chart row and no joint**: `body.pcurve(he)` and `body.joint(he)` are both `None` for 12v1, 3v1, 13v1 and 4v1. Before the act, all four held both. The edges' descriptions are renamed onto the copy (above), but `Body::one_record` (`recharted_onto`) re-mints no row on a curved chart.

So `pcurves::Lift::read` on the face's loop answers `LiftGap { half_edge: 12v1 }`, and `cover::bounded_chart_window` finds no window. The torus face's cover falls back to the whole tube: its padded box goes from x ±0.8, y [−0.5, 0] to x ±1.3, y [−0.5, 0.5]. That wider box is what brings (A3, B3) and (A4, B3) into the section walk's scope (`section_pairs`' box overlap). (A4, B3) then refuses `Tangent("pt_near_tube")`. The glued waist pair is (A5, B3), and the guard's exemption answers it as on the base. (A3, B3) and (A4, B3) are other faces of A, not exemption misses.

On the base the same act runs at the result, after every stage that reads a cover, so nothing reads the missing rows. The defect is the act's: it leaves a moved face on a curved chart with no chart rows. It is not a key comparison the seed or `GluedPairs` answers.

## Fix

The act re-mints the moved faces' rows on the kept chart, through the site mint the description doors use (`Body::description_rows`, `pcurves::apply_site_rows`), or reads them across where the kept chart is the moved record's value bit for bit. Then this row's interim predicate goes, and mutant M9 (a curved set acted on at the door) leaves the four `germ_torus_doors` rows green.

## Interim in stage 1

`boolean::glue`'s `KeptSet::acts_at_door`: a set whose kept record is curved is not acted on at the door, and the result acts on it through the face lineage (`Seed::Deferred`, `OneRecordTokens::of_result`). This row's fix removes the predicate.

## Closed by the fix (2026-12-05)

`Body::one_record` reads the moved faces through the site mint as it finds them (`Body::site_mint_read`), before the re-chart drops their rows, then re-charts, then plans every loop of each on the chart it is left on (`Body::plan_site_mint_read`) and writes the rows (`pcurves::apply_site_rows`). The read comes first because the site mint re-mints only a face that stores a row (`StoredRows::remints`), and a face the re-chart empties stores none. The site mint is split into its read and its plan for this; `Body::plan_site_mint_of` is the two in a row, as before. A neighbour keeps its halves' rows: the edges the act re-describes keep their carriers and intervals. A moved face on a spline chart is left as found (`SiteFace::moved`), as every door that moves a minted loop leaves it.

`KeptSet::acts_at_door` and `Seed::Deferred` are deleted with the interim: every set is acted on at the door. Mutant M9 inverts, and the four `germ_torus_doors` rows are green with the act at the door. The new row `boolean::glued_pair_rows::the_act_leaves_every_moved_face_with_its_rows` (two drums on one axis: one inside the other, a curved kept chart and a planar one facing the same way; one standing on the other, a planar kept chart facing against the moved face) asserts that every half-edge of both operands stores the row and joint after the door that it stored before. It is red when the act writes no rows.

