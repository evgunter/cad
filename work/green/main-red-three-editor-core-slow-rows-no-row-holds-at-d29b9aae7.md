---
id: main-red-three-editor-core-slow-rows-no-row-holds-at-d29b9aae7
kind: issue
title: main red: three editor-core slow rows fail at d29b9aae7 and no row says so
status: open
opened: 2026-12-24
priority: P2
cost: E
---


Three `editor-core` rows in the slow set fail on main at `d29b9aae7`
(2026-12-24, a debug build in a cloud container, default ε). They were met
in the slow set of PR 10499, and fail with the same text at its head and at
that merge base. Not bisected, so which commit moved each is unknown.

- **`a_tilted_cut_with_a_pocket_parts_and_is_never_a_flip::the_leaves_that_differ_are_parted_and_none_is_a_flip`**
  (`crates/editor-core/tests/a_tilted_cut_with_a_pocket_parts_and_is_never_a_flip.rs:185`).
  With the read door shut, certified, parted and budget leaves are
  18/31/15, pinned 18/33/13. No leaf is a flip and 18 still certify: two
  leaves that parted at the glue query are refused for the leaf budget.
- **`a_symbolic_nodes_key_is_its_expression_and_its_number::a_nodes_values_with_no_expression_keep_their_names_whatever_was_minted_before`**
  (`crates/editor-core/tests/a_symbolic_nodes_key_is_its_expression_and_its_number.rs:337`).
  It fails at its premise, "the hole's wall mints": the replay of an
  extruded plate with a round hole mints no value without an expression.
  The property it is for, that a node's names do not depend on what was
  minted before it, is then not tested. If the wall now keeps its
  expressions, the row needs another document that mints.
- **`a_loft_refusal_asks_for_what_the_loop_can_take::three_sections_of_different_counts_come_to_one`**
  (`crates/editor-core/tests/a_loft_refusal_asks_for_what_the_loop_can_take.rs:801`).
  The order rectangle, circle, hexagon, followed as worded, is refused at
  rest: four edges convex on one side and concave on the other. The test
  gives its hexagon radius 0.7 so as to avoid that refusal, and
  `the-loft-door-builds-bodies-with-a-mixed-dihedral-along-a-ruled-seam`
  records that every order built at 0.7. That is no longer so.
