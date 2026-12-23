---
id: the-question-refuses-a-pair-at-a-slits-end-where-its-face-rim-runs-straight-through
kind: issue
title: The question refuses a face pair at a slit's end vertex where the face's own rim runs straight through it (Uncertified, Departure, at a shared vertex)
status: closed
closed: 2026-12-23
pr: 10023
branch: embedgate/plane-slit-end
opened: 2026-12-14
priority: P1
cost: H
refs: [8781, the-question-refuses-faces-meeting-at-a-cut-or-span-piece-of-a-flush-line]
---

## Finding

With the edge-face tie (PR 8781, `embedgate/edge-face-ties`), four tests that refused `SelfContactUnread { EdgeFace }` now refuse in the question instead. They refuse `EmbeddingUncertified { Uncertified { shared: Vertex(_), arm: Departure } }`:
- `three_solids_on_one_line::a_prism_against_a_contact_line_on_a_bisector_builds_or_refuses_typed_in_every_op`
- `three_solids_on_one_line::a_prism_whose_face_holds_the_line_builds_in_every_member_order`
- `three_solids_on_one_line::the_plate_against_an_edge_lying_in_a_face_builds_in_every_op`
- `three_solids_on_one_line::the_plate_joins_an_edge_lying_in_a_face_as_one_body`

One of the four was dumped at 8fcf841e1: `a_prism_whose_face_holds_the_line…`, member order [2, 0, 3, 1], step 2, the pair `10v3`/`14v1` at `Vertex(10v1)`. In it, the pair splits at `10v1` to the cell floor (width 2e-3), and at every cell neither face is presented:
- **`14v1`** is the vertical face holding the line, and it is `Local`. Its slit, the piece `2147484288v1` with one use of each sign, ends at `10v1`. At that same vertex the face's own top edges `27v1` and `28v1` meet on one line. So the cell holds three line edges at a vertex, two of them a straight corner, and no arm of `present_plane` reads that (`crates/topo/src/injective.rs:6909`–`6960`).
- **`10v3`** is the top plane, and it is `Structural` at `10v1`. Four line edges end there: `14v3`, `19v1`, `27v1` and `28v1`. `sectors` does not find the two visits its walk needs (`injective.rs:6880`).

Both faces are classed (`27v1` and `28v1` are `Crease(Concave)`), so this is not the flush-line class of `the-question-refuses-faces-meeting-at-a-cut-or-span-piece-of-a-flush-line`, which is a separator failure with both faces presented.

## Next

1. Dump the other three tests, to see whether each one is this vertex.
2. Decide what reads a plane face at a vertex where a slit ends on a straight run of its rim. One option is to read the straight run as one side, as part 2 of the flush-line row's Next proposes. Then the slit and the run are two line edges at a corner, and `pieces` reads them.
3. Decide what reads the four-edge vertex of `10v3`. That needs to know why its walk gives no two visits there.

## All four dumped (2026-12-23)

On `embedgate/merge-main` `eb80d42a8` all four tests are this vertex, and so is `sweep::all join_pierce_runs_sweep::the_outer_lane_prefers_a_clean_arc_at_an_exact_tie`, where the rim turns 141° at the slit's end: the rim need not run straight. In all five the slit is **not** shared by the pair.

- **The slit's face** holds the rim's two edges and the slit's piece, and `segment` refuses the slit's two uses. An unshared slit bounds nothing of the face, so the face without it is a superset of its part, read by `straight` or `pieces` as it is today.
- **The partner** (the four `three_solids_on_one_line` tests) is `the-lift-lists-no-walk-of-a-ringed-or-tie-cut-face-so-a-plane-vertex-passed-twice-refuses`.

In a prototype (`probes/plane-vertex-many-edges/` on `embedgate/plane-vertex-many-edges`) either fix alone passes the four, and the first alone passes the fifth.

## Closed

A slit the pair does not share is left out of its face (`injective::on_no_loop`), and the vertex a ring passes twice is read at each visit. All five tests pass.
