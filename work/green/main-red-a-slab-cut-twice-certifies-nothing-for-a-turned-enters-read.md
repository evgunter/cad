---
id: main-red-a-slab-cut-twice-certifies-nothing-for-a-turned-enters-read
kind: issue
title: Main red: a slab cut level and then upright certifies nothing over its box, where an edge reads as entering a face and at the nominal it does not
status: parked
blocked_on: [a-corner-is-divided-by-a-direction-that-the-kernel-draws]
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
of 2026-12-27, about 03:00Z.

**The merge that turned it red is PR 9980** (`e88b622677d`, 2026-12-26): the row passes on its first parent `33a3f5633c1` and
fails on the merge, run alone on each. That PR reads a moving value's ends through its expression. Which of its readers the slab
met is not traced. A square block under a tilted cut is refused by the same reading on both sides of it
(`boxfinish/a-tilted-cut-of-a-square-block-with-a-toleranced-corner-certifies-over-no-range`).

**The cause** (BOXFINISH orchestrator, 2026-12-27): the cut of a corner is moved over the box and not at the nominal, as in
`main-red-an-edge-face-search-over-a-wide-box-reads-an-edge-enter-where-its-nominal-does-not`
(`a_boolean_over_a_wide_box_leaves_its_nominals_record_interval`). Both wait on
`boxfinish/a-corner-is-divided-by-a-direction-that-the-kernel-draws`.
