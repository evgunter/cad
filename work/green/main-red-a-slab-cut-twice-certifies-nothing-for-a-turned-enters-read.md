---
id: main-red-a-slab-cut-twice-certifies-nothing-for-a-turned-enters-read
kind: issue
title: Main red: a slab cut level and then upright certifies nothing over its box, where an edge reads as entering a face and at the nominal it does not
status: open
opened: 2026-12-27
priority: P1
cost: M
---

`editor-core::all a_body_cut_twice_certifies_over_its_box::a_slab_cut_level_and_then_upright_certifies_whole_in_one_leaf`
(`crates/editor-core/tests/a_body_cut_twice_certifies_over_its_box.rs:111`, slow set, ε 1e-9) is red. At `w = 1.13 ± 1e-3`
no leaf certifies, where one should hold the whole box:

    FlipCrossing { … predicate: "geom_brep::EntersRead::Enters", from: Zero, to: Negative }

So the box answers the edge's entering another way than the nominal does, with a definite sign.

Seen in the slow run 52036411068 on PR 11768's head, and the same on that head with the PR's change switched off, both on main
of 2026-12-27, about 03:00Z. Which merge turned it red is not traced.

`a_boolean_over_a_wide_box_leaves_its_nominals_record_interval` is red on the same predicate
(`main-red-an-edge-face-search-over-a-wide-box-reads-an-edge-enter-where-its-nominal-does-not`). Whether one cure takes both
is not known.
