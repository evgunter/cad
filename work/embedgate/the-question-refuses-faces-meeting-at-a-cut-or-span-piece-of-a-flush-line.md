---
id: the-question-refuses-faces-meeting-at-a-cut-or-span-piece-of-a-flush-line
kind: issue
title: The injectivity question refuses face pairs at a piece of a cut or span-tied line edge where they meet flush (Uncertified, SecondOrder or Departure)
status: open
opened: 2026-12-08
priority: P1
cost: H
---


## Finding

With the edge-span tie (`embedgate/edge-span-ties`), the gate reads every edge-span record of the census as a tie. 15 tests that refused `SelfContactUnread { EdgeSpan }` now reach the question, and it refuses them typed, `EmbeddingUncertified { Uncertified { shared: Edge(<piece>), arm } }`, always at a **piece key** (`clearance::piece_key`, slot past 2³¹):
- 12 in the second-order arm, the wedge-0/2π edge reading (`injective::departure`, `second_order_edge`);
- 3 in the departure arm.

They fail closed; nothing reads Ok unread. But they are valid bodies, prisms touching or flush along one line:
- `three_solids_on_one_line`: `three_prisms_flush_along_one_line…`, `four_prisms_touching_along_one_line…`, `the_line_less_the_moved_bridge…`, `a_prism_moved_off_the_line…`, `a_third_prism_crossing_the_wedges…`, `an_edge_crossing_both_wedges…`, `the_recourse_of_a_prism_crossing_a_face…`;
- `union_pinch_member_order` ×7;
- `a_keel_on_the_floor_subtracts_as_a_slit::a_fate_corner_inside_an_edge_of_its_faces_division_builds`.

Two causes are possible, and neither is confirmed:
1. **A presentation across a cut.** A planar face whose rim is cut at a 180° vertex holds two collinear pieces, and its presentation (`partial_zero`'s clips, `Zero::along`) may not read a zero side across that vertex, so the second-order arm reads no zero along the piece. Two changes were tried and did not certify the shapes above: per-piece chart images interpolated on the line, and the outer walk restored with the pieces in loop order. Both were reverted.
2. **A flush tie.** Where the two faces are of different edges tied along the span, `class_of` reads no class across the tie (PR 8650), so a flush pair refuses at first order by design: "a tangent tie refuses at first order, fail-closed". PR 8650 left 3 vertex-tie bodies refusing in the same way.

The first step is to dump one failing pair's rims and presentations, and whether the failing class's two pieces carry the same interior names (a reviewer's note on PR 8750), and whether the failing class's two pieces carry the same interior names (a reviewer's note on PR 8750) (`three_prisms_flush_along_one_line_build_undeclared_in_every_member_order`, step 3, the shared piece) and see which of the two it is.
