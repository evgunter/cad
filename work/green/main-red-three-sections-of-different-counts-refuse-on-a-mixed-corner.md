---
id: main-red-three-sections-of-different-counts-refuse-on-a-mixed-corner
kind: issue
title: Main red: a loft advised to one count over three sections refuses on an edge that turns from convex to concave
status: open
opened: 2026-12-24
priority: P2
---

`editor-core::all a_loft_refusal_asks_for_what_the_loop_can_take::three_sections_of_different_counts_come_to_one` (`crates/editor-core/tests/a_loft_refusal_asks_for_what_the_loop_can_take.rs`) is red at the default ε in main's nightly 51517239357 (main at `b5f71c32d3`, 2026-12-24) and on main at `26b314e1b8`. The merge that turned it is not found.

The row follows the loft's own advice until the sections have one count, and the loft then has to build. For a rectangle, a circle and a path, in that order, it follows both sentences and the body is refused:

> the lofted body is not a finished body: faces meet badly at an edge (4): along an edge, the faces meet at a convex corner on one side and a concave one on the other of the stretch of the edge from piece 0 at 17/256 to piece 0 at 69/1024 of its contact reading, so they turn tangent inside it, too near to classify.

It is the refusal of `work/loftmatch/the-loft-door-builds-bodies-with-a-mixed-dihedral-along-a-ruled-seam.md`, which says that this row's hexagon has a radius of 0.7 to stay clear of it. It no longer does. A person who follows the advice meets the same thing.
