---
id: main-red-three-slow-editor-core-rows-that-no-row-names
kind: issue
title: Main red: three slow rows of editor-core that no row names, at the default epsilon
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Run by name on a tree of main at 9a2f838eec7 with one change to `topo`'s tangent table
(`contact_verify::at_both_ends`), and again with that change switched off: the three fail alike. A
clean main was not built. Neither the cause nor the commit of any was looked for.

- `a_boolean_over_a_wide_box_leaves_its_nominals_record_interval::a_boolean_over_a_wide_box_leaves_its_nominals_record`
  (`crates/editor-core/tests/a_boolean_over_a_wide_box_leaves_its_nominals_record_interval.rs:169`): "the
  sweep's edge-face search" records 4,987 decisions over the box and 4,990 at its nominal, first apart at
  the 971st, `geom_brep::EntersRead::Enters`, Zero on one side and Positive on the other. It passed in the
  nightly of main at 8ac85a28f1.
- `coincidence_door::a_pin_in_a_bore_is_a_contact_the_census_cannot_look_at`
  (`crates/editor-core/tests/coincidence_door.rs:2986`): "no node decides a coincidence" is wanted, and one
  is decided.
- `coincidence_door::two_copies_on_one_axis_glue_their_walls_on_one_axis`
  (`crates/editor-core/tests/coincidence_door.rs:3112`): `Meet VertexFusion` rows read
  `unproven/Numeric/Budget` where `unproven/Numeric/OneConstruction` is wanted.
