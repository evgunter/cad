---
id: main-red-a-slab-cut-twice-certifies-nothing-for-a-turned-enters-read
kind: issue
title: Main red: a slab cut level and then upright certifies nothing over its box, where an edge reads as entering a face and at the nominal it does not
status: closed
opened: 2026-12-27
priority: P1
cost: M
closed: 2026-12-27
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

## Closed (2026-12-27): pinned red at ε 1e-9, its fix on BOXFINISH's row

Red on main at the default ε alone (GREEN, lane A, round 12, locally), as
above: at `w = 1.13 ± 1e-3`, `FlipCrossing` on `geom_brep::EntersRead::Enters`
from `Zero` to `Negative`, no leaf certified. It passes at 1e-6 and at
1.37e-12, here and on the 12-27 nightly. The turn is PR 9980's, and its cause
is the BOXFINISH orchestrator's reading above, so the fix is
`boxfinish/a-corner-is-divided-by-a-direction-that-the-kernel-draws` (P0,
open). GREEN's round 12 PR pins the row at 1e-9 to that stop
(`test_utils::pinned_red::row`, citing the BOXFINISH row), so the slow set
reads green until that row lands and the pin goes red. Not from nearpoint.
