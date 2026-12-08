---
id: a-slit-on-an-edge-another-tie-reads-as-pieces-refuses
kind: issue
title: The at-rest gate refuses a line edge on a face's interior whose edge another tie already reads as pieces (SelfContactUnread EdgeFaceOnTiedEdge)
status: open
opened: 2026-12-08
priority: P2
cost: M
---


## Finding

`census::self_ties` reads one tie reading per piece. A slit whose edge is also tied end to end to another edge, or along a span (PR 8750), refuses `SelfContactUnread { kind: EdgeFaceOnTiedEdge }`.

Three `three_solids_on_one_line` tests refuse this way, where they refused `EdgeFace` before the slit reading: `a_contact_line_beside_a_face_holding_it_builds_in_every_op`, `a_contact_line_in_a_face_of_the_other_builds_in_every_op`, and `a_split_of_an_edge_lying_in_an_earlier_face_reads_its_vertex_against_it`.

Reading one would let a slit piece be a member of a span class (`clearance::Pieces`). The class's least piece is then a rim of the face as well as of the edges' faces, and each face's uses are kept, as for two tied edges.
