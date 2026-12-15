---
id: a-straight-corner-of-two-stored-lines-one-only-to-a-rounding-is-read-as-two-pieces
kind: issue
title: A straight corner whose two line edges are one line only to a rounding (a turned pose) is read as a corner's two pieces, and a flush pair across it refuses Departure
status: dispatched
opened: 2026-12-14
priority: P1
cost: M
branch: embedchart/straight-rounding
---

## Finding

Found by `embedchart/collinear-chain` (the straight corner, `present_plane`'s `straight` in `crates/topo/src/injective.rs`) on a merge with `embedgate/gate`.

- **Witness**: `a_keel_on_the_floor_subtracts_as_a_slit::a_fate_corner_inside_an_edge_of_its_faces_division_builds`, pose "turned about z", `y ∪ x`. With `cusp` probed off (`TMP_NOCUSP`, EMBEDGATE's part) it refuses `Uncertified { a: 13v1, b: 20v1, shared: Edge(<piece 2147486081v1>), arm: Departure }`. Every other pose builds.
- **Why.** Face `13v1` holds edge `19v3` and the piece, on one line through vertex `9v1`, a straight corner with one edge shared. In the poses that build, the two carriers are one stored line as values (`one_stored_line`: directions one value, the run between origins along them to the point zero), so the corner is one side run past the shared piece (`Zero::Past`). Turned about z, the two lifts' directions are brackets (direction ≈ (−0.605, 0.796, 0)), so they are not one line as a value. The corner then stays a corner's two pieces, and the piece across `19v3` has its vertex for its zero and no rate along `19v3` (the original cause of `a-chain-of-collinear-shared-line-edges-has-no-departure-separator-…`).
- **A translation alone loses it too**, with no turn: review A (PR 9317) measured the straight sector moved to the non-dyadic offset `(0.1, 0.3, −0.7)` read as a Pair. The two rims' stored origins then differ by a rounding off their line, so `one_stored_line`'s cross product is not the point zero. The offset is pinned by the presentation rows `two_straight_faces_overlapping_across_both_rims_are_never_parted_in_any_pose` and `a_partner_overlapping_a_straight_face_across_one_rim_is_never_parted` (`one_line_as_values`). A dyadic offset `(0.5, 0.25, −0.75)` and a far one `(1024, −3, 7)` keep it.
- **Two more witnesses, behind EMBEDGATE's `cusp` fix** (PR 9341 head `8ea9f752e8` merged with PR 9317, `embedchart/collinear-chain-measure-cusp`, 2026-12-15): `union_flush_onto_edge_contact::a_pinch_line_in_a_face_flush_with_both_bricks_builds_in_every_op` (7v5/18v1) and `…::every_tied_strut_witness_holds_with_its_vertex_pairs_reversed` (3v1/20v1) refuse `Departure` at whole edge `34v1`.
  - Their faces' straight corner at `8v1` joins edge `26v1` (`25v1`) to `34v1`. Both are along `+z` through the one origin `(0, 0, 0.5)`, but the first's stored direction carries a turn's rounding, `(3.06e-17, 0, 1 ± 1e-16)`, against the second's exact `(0, 0, 1)`.
  - So they are one line only to a rounding, not as values, and the corner stays two pieces. This is the same class as the keel's turned pose.
- **Fail-closed, by design.** Straightness is decided from the stored lines and never by an angle (`a_corner_a_rounding_off_straight_is_two_pieces`). Two carriers that are one line only to a rounding may form a reflex corner a rounding past straight, and the half-plane would then miss a sliver of the face.
- **What would certify it**: a reading of a corner straight to the band, a half-plane with a conceded strip. That changes what is certified, so it is a design question (EMBEDCORNER's presentation, `present_plane`), not a local fix.


