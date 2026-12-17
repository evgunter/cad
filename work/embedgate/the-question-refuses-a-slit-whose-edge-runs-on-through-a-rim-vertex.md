---
id: the-question-refuses-a-slit-whose-edge-runs-on-through-a-rim-vertex
kind: issue
title: The injectivity question refuses a slit whose edge runs on past a vertex of the face's rim (Uncertified, Departure)
status: open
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
