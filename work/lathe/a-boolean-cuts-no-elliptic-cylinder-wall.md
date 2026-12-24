---
id: a-boolean-cuts-no-elliptic-cylinder-wall
kind: issue
title: A Boolean and a split refuse to cut an elliptic cylinder's wall
status: open
opened: 2026-12-24
priority: P1
cost: M
---

A plane's section with an elliptic cylinder is a section value
(`crates/geom-brep/src/pair_section.rs`), but two rosters keep the kind out:

- `boolean_arm_exists` (`crates/topo/src/boolean/reduce.rs`) refuses a pair
  whose elliptic face's box the other operand meets. A body clear of the
  wall unions with it and measures right
  (`crates/step-import/tests/an_elliptic_cylinder_crosses_the_wire.rs`).
- `splitting/classify.rs`'s carrier gate refuses a cutting plane.

Behind them, these arms read a round cylinder alone and answer `None` or
refuse for the kind, and each is to be decided as the roster opens:
`boolean/join.rs` (a closed conic that winds round a cylinder),
`boolean/slit.rs`'s `bend_across`, `boolean/sectors.rs`'s sector rows,
`link.rs`'s `Round::of` and `RuledChord`, `ring_path.rs`'s `Quadric`,
`chord_join.rs`'s `section_reach` and `wall_chart`, `glue.rs`'s `ruled` (a
tangency glued along a ruling), and `offset_axial.rs`'s `surface_residual`,
which answers poison for the kind.

## Done when

A box subtracted from, united with and intersected with an elliptic post
across its wall matches its closed-form volume, as does the post split by a
square, a leaning and an axial plane.
