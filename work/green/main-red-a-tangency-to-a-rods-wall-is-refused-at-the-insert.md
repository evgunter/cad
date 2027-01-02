---
id: main-red-a-tangency-to-a-rods-wall-is-refused-at-the-insert
kind: issue
title: "Main red: three slow rows name a part's face in its host without the mark that the name is a part's"
status: open
opened: 2026-12-30
priority: P2
cost: E
---

`editor-core::all a_document_sweeps_along_a_screw::a_tangency_to_a_rods_wall_is_unproven`
is red on main `720795aa4b8`, run alone and in a run of every editor-core row
(2026-12-30). It is on the slow list, so no PR's CI shows it. It has no other
row.

It panics where the test inserts a node (`tests/fixture/mod.rs`, `step`), with
`DeclareNamesMissingNode`: the name is a face, a `Lateral`, and its `minter` is a
node that the document does not hold.

**Two more, in the viewer**, red on the same commit with the same messages (its
slow set was run on 2026-12-30):

- `viewer::all placement_editor::a_circular_pattern_copy_is_a_target_whose_rotation_is_applied_once`:
  the name read is `[OfPart(…)]` and the one expected is the part's own.
- `viewer::all node_badges::every_surface_names_the_row_the_tree_names_for_a_chained_node`:
  its premise fails, since the picked face, held by the part's own name, is
  `Vanished`.

**The likely cause, read and not traced**: `103c39f839b` (2026-12-26) made a
part's name in its host say so, with one segment `OfPart(of)` (names README). The
three tests still give the part's own name there. In the first,
`traced_on_a_rod` gives one `wall` name both to the rod's own document and to the
host that holds it as a part. If so, the tests have to name each face as the
host does, and what they ask stands.
