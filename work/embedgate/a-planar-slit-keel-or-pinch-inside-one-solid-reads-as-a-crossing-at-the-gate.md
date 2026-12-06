---
id: a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate
kind: issue
title: A slit, keel, pinch or shared line inside one solid, held by no record, reads as a crossing at the at-rest gate
status: open
opened: 2026-12-06
priority: P0
cost: M
design: true
---

## Finding

Measured on `embedgate/gate` (main merged 2026-12-06) by the census in `the-at-rest-gate-certifies-embedding`'s `## Measured (lane C, 2026-12-06)`, harness `embedgate/gate-measure`.

The gate asks each solid's faces against each other
(`AtRestBody::embedded`, `topo/src/validate.rs`). Where one solid meets
itself along a slit, a keel, a pinch or a line three pieces share, and
the door that built it holds no contact record between the two cells,
the question reads two faces meeting off every shared edge and vertex.
It answers `Crosses`, at a distance of 0 to 4e-11 m, and the gate refuses
`BoundaryMeetsItself`. Where a record is held, the gate refuses
`SelfContactUnread` instead (`[open.self-contact]`). Either way a valid
body does not finish.

84 tests go red this way (81 Plane/Plane, one Plane/Sphere, one
Plane/Cylinder, one more in the sweep sample; about 135 across the
workspace once `sweep::all` is extrapolated). The doors are the
Boolean's `gate` and `split`, plus `test_support::finished`. Examples:

- `a_keel_on_the_floor_subtracts_as_a_slit` (10 rows): the slit's two
  coincident edges in the floor;
- `three_solids_on_one_line` (11), `split_pinch_keeps` (5),
  `name_invariance` (5), `a_ring_crossed_along_its_line_places_its_germs_apart` (5),
  `a_keel_tree_in_the_plane`, `a_keel_ring_in_an_elliptic_section`,
  `a_slit_tip_at_a_cone_apex_reads_its_full_turn`;
- named for a refusal, and possibly a true crossing whose pin moves
  (untraced): `a_face_inside_an_edges_wedge_refuses_at_tier_3_prime::the_keel_in_the_floor_refuses_at_tier_3_prime`,
  `a_doubled_line_does_not_revert`'s refusing rows,
  `three_solids_on_one_line::an_edge_crossing_both_wedges_refuses_typed_in_every_op_and_its_recourse_builds`.

## The doors that build them

Of the 83 planar rows: the Boolean's `gate` built 53 (45 through
`boolean_pipeline`, 8 through its `fallback`), `split` built 23, and a
test fixture (`test_support::finished`, `posed_crown_kept`) built 7.
None of these doors writes a record of the meeting. If a door records
the contacts it makes (HELDRECORDS' ground), the Boolean and `split`
owe one here, and the gate would then refuse these bodies
`SelfContactUnread` rather than `BoundaryMeetsItself`. The gate is not
changed for them.

## The question

The slit's two edges are distinct, coincident, and share their end
vertices. Nothing ratified says whether that is a place the solid
"meets itself only along its own edges" (`[topology.tiers]`), or a
contact a door owes a record for, which `[open.self-contact]` would then
refuse. That makes it a design question for Ev, and the gate cannot land
until it is answered: about 220 valid bodies (this row plus the
recorded self-contacts) refuse.
