---
id: main-red-an-edge-face-search-over-a-wide-box-reads-an-edge-enter-where-its-nominal-does-not
kind: issue
title: Main red: a boolean's edge-face search over a wide box and at its nominal decide one EntersRead apart
status: open
opened: 2026-12-26
priority: P1
cost: M
---


`a_boolean_over_a_wide_box_leaves_its_nominals_record_interval::a_boolean_over_a_wide_box_leaves_its_nominals_record`
(`crates/editor-core/tests/a_boolean_over_a_wide_box_leaves_its_nominals_record_interval.rs:169`, slow
set, ε 1e-9). In "the sweep's edge-face search" it records 4,987 decisions over the box and 4,990 at
its nominal, first apart at the 971st: `geom_brep::EntersRead::Enters`, Zero on one side and Positive
on the other.

It passed in the nightly of main at 8ac85a28f1. It is red at 9a2f838eec7, on a tree with PR 11756's
change to the tangent table and again with that change switched off. The commit was not looked for yet.
