---
id: a-straight-corner-of-two-stored-lines-one-only-to-a-rounding-is-read-as-two-pieces
kind: issue
title: A straight corner whose two line edges are one line only to a rounding (a turned pose) is read as a corner's two pieces, and a flush pair across it refuses Departure
status: open
opened: 2026-12-14
priority: P2
cost: M
---

## Finding

Found by `embedchart/collinear-chain` (the straight corner, `present_plane`'s `straight` in `crates/topo/src/injective.rs`) on a merge with `embedgate/gate`.

- **Witness**: `a_keel_on_the_floor_subtracts_as_a_slit::a_fate_corner_inside_an_edge_of_its_faces_division_builds`, pose "turned about z", `y ∪ x`. With `cusp` probed off (`TMP_NOCUSP`, EMBEDGATE's part) it refuses `Uncertified { a: 13v1, b: 20v1, shared: Edge(<piece 2147486081v1>), arm: Departure }`. Every other pose builds.
- **Why.** Face `13v1` holds edge `19v3` and the piece, on one line through vertex `9v1`, a straight corner with one edge shared. In the poses that build, the two carriers are one stored line as values (`one_stored_line`: directions one value, the run between origins along them to the point zero), so the corner is one side run past the shared piece (`Zero::Past`). Turned about z, the two lifts' directions are brackets (direction ≈ (−0.605, 0.796, 0)), so they are not one line as a value. The corner then stays a corner's two pieces, and the piece across `19v3` has its vertex for its zero and no rate along `19v3` (the original cause of `a-chain-of-collinear-shared-line-edges-has-no-departure-separator-…`).
- **Fail-closed, by design.** Straightness is decided from the stored lines and never by an angle (`a_corner_a_rounding_off_straight_is_two_pieces`). Two carriers that are one line only to a rounding may form a reflex corner a rounding past straight, and the half-plane would then miss a sliver of the face.
- **What would certify it**: a reading of a corner straight to the band, a half-plane with a conceded strip. That changes what is certified, so it is a design question (EMBEDCORNER's presentation, `present_plane`), not a local fix.


