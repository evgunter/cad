---
id: the-question-refuses-a-slit-whose-edge-runs-on-through-a-rim-vertex
kind: issue
title: The injectivity question refuses a slit whose edge runs on past a vertex of the face's rim (Uncertified, Departure)
status: closed
closed: 2026-12-23
pr: 10023
branch: embedgate/plane-slit-end
opened: 2026-12-08
priority: P1
cost: H
---


## Finding

The slit reading (`embedgate/edge-face-ties`, `clearance::boundary_of`) certifies a line edge lying in a planar face where the overlap ends inside the face (a puncture) or where the edge ends at a vertex of the face's rim. Where the edge runs on past a rim vertex, the question refuses `EmbeddingUncertified { Uncertified { shared: Edge(<slit piece>), arm: Departure } }`: partly over the face and out through a corner, or across it through two corners. It refuses typed and never reads Ok.

- Pinned as refused in `record_ties::a_line_edge_tied_along_a_faces_interior_is_a_slit_of_it_and_nothing_else` (rows "partly over, out through a corner" and "through two corners").
- Four `three_solids_on_one_line` tests now refuse `Uncertified { shared: Vertex, arm: Departure }` where they refused `EdgeFace`: `a_prism_against_a_contact_line_on_a_bisector…`, `a_prism_whose_face_holds_the_line…`, `the_plate_against_an_edge_lying_in_a_face…`, `the_plate_joins_an_edge_lying_in_a_face_as_one_body`. One of them, `a_prism_whose_face_holds_the_line…`, was dumped, and it is not this class. The slit there ends at a vertex where the face's own rim runs straight on, and neither face is presented. It is filed as `the-question-refuses-a-pair-at-a-slits-end-where-its-face-rim-runs-straight-through` (on `embedgate/flush-piece-diagnosis`). The other three are not dumped.

A likely cause: at the rim vertex, the edge's faces continue past the face's corner, so the edge's face presented against the slit piece has a zero side that runs on past the shared cell (`injective::partial_zero`, `Along::open`). The departure arm reads such a side only on the separating face's own zero set. A second possible cause (reviewer B on PR 8781): the run a slit's face keeps from the slit's edge is read from the edge's whole carrier (`rest_facts.rs:379`, `WedgeReach::run_from_edge`), not from the slit's piece. Where the edge runs on through a rim vertex, the face's run from that carrier reads about zero at the vertex, so the departure arm's extent there is about zero and no separator parts at it.

The next step is to dump the failing pair's presentations and its extent at the corner.

## Two edges tied on one face (2026-12-23)

Dumped on `embedgate/merge-main` `eb80d42a8`: `three_solids_on_one_line`'s `the_line_less_the_moved_bridge…` and `an_edge_crossing_both_wedges…` refuse at `17v3`/`24v5`, shared edge `3v9`, vertex `47v5`. The partner's edge runs on through the rim vertex, as here, but `3v9` is no slit. It is two edges tied end to end, both on `17v3`'s own loop (`27v3 > 3v9`, `3v9 > 60v9`), lifted as one rim with a use each way. The rim runs straight at `47v5`.

- `segment` refuses the rim's two uses, `Structural` along the whole edge, and the partner's side runs on past the shared edge, which the carrier arm does not read. So no arm reads the pair.
- Read as two sides, the pair meets a second fact: `class_of` gives the name one crease, so the half of `17v3` across the line is held to the turn of an edge it does not bound, and `17v3`/`26v7` refuses `TurnContradicted`. The rim keeps no edge per use.
- A prototype (`probes/plane-vertex-many-edges/` on `embedgate/plane-vertex-many-edges`) that reads the two visits as sectors, the edge alone as two half-planes, and no class there, passes both tests whole. Holding each half to its own edge's turn is the reading to weigh against it.

The record rows' "through a corner" cases were not run.

## Closed

- A slit the pair shares that ends at a rim vertex cuts the loops' one visit there in two, each part a two-line corner with the slit for a side. `record_ties`' "partly over, out through a corner" and "through two corners" are embedded, and the same bodies with a block through the edge past the face, or through the face, still cross.
- Two edges of one face tied into one name are the face's rim on both sides, each half held to its own edge's turn. The two `three_solids_on_one_line` tests pass.

A slit ending where the loops make more than one visit is not read, and refuses. No body is known to need it. It has its own row, `a-slit-ending-where-the-loops-make-more-than-one-visit-is-read-by-no-sectors`.
