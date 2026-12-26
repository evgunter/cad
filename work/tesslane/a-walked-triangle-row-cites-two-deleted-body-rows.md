---
id: a-walked-triangle-row-cites-two-deleted-body-rows
kind: issue
title: sizing's walked-triangle row says its triangles are certified on bodies by two split_rulings rows that were deleted
status: open
priority: P4
cost: E
opened: 2026-12-14
---


Found by the `[mesh.boundary]` unit (`tesslane/mesh-boundary-read`), checking the rows its tracker row names.

`crates/mesh/src/sizing.rs`, the doc of the test `a_walked_triangle_lands_at_delta`, says the walked triangles "are certified per triangle on bodies by `split_rulings`' `a_one_chord_face_through_the_apex_with_both_sides_split_meshes` and `a_walked_face_whose_neighbour_holds_both_rims_shares_no_edge`". `crates/mesh/tests/split_rulings.rs` was deleted on 2026-12-12 (commit `15e7532cb0`, "the slow split-ruling rows; split_rulings.rs is gone"), its bodies being ones the at-rest gate refuses; `work/tesslane/mesh-coverage-lost-with-the-gate-refused-fixtures.md` lists both rows among the coverage lost. The sentence therefore cites certification no row in the tree performs.

What closing it takes: either a body the gate passes on which walked triangles are certified per triangle, cited in place of the two, or the sentence saying the theorem is held on the walk alone.
