---
id: a-slit-on-an-edge-another-tie-reads-as-pieces-refuses
kind: issue
title: The at-rest gate refuses a line edge on a face's interior whose edge another tie already reads as pieces (SelfContactUnread EdgeFaceOnTiedEdge)
status: closed
opened: 2026-12-08
closed: 2026-12-23
priority: P2
cost: M
---


## Finding

`census::self_ties` reads one tie reading per piece. A slit whose edge is also tied end to end to another edge, or along a span (PR 8750), refuses `SelfContactUnread { kind: EdgeFaceOnTiedEdge }`.

Three `three_solids_on_one_line` tests refuse this way, where they refused `EdgeFace` before the slit reading: `a_contact_line_beside_a_face_holding_it_builds_in_every_op`, `a_contact_line_in_a_face_of_the_other_builds_in_every_op`, and `a_split_of_an_edge_lying_in_an_earlier_face_reads_its_vertex_against_it`.

Reading one would let a slit piece be a member of a span class (`clearance::Pieces`). The class's least piece is then a rim of the face as well as of the edges' faces, and each face's uses are kept, as for two tied edges.

## Closed

The gate asked whether the slit's **edge** was in another tie, where the rule is
one tie per **piece**. In every body the three tests build, the slit and the span
of one edge lie beside each other: the prism's edge lies in the wedge's face up to
that face's top, and along the upright prism's edge above it. 92 slit pieces were
read on such edges over the three tests, and none was a piece of a span. So the
gate reads both ties, and the question needed nothing
(`census::ties::lie_beside`).

A piece in both ties still refuses, and so does a slit on an edge tied end to end
to another. No body asks for one. The span's other edge would lie in the face there
too: where the body holds no record of that, the refusal names the edge and the face
(`EdgeFaceUnrecordedPair`), and with one it is `EdgeFaceOnTiedEdge`
(`record_ties::a_piece_in_a_slit_and_a_span_both_refuses`). The
question, handed the slit with that record missing, reads the solid embedded, so the
refusal is what keeps the tie from being inferred.
