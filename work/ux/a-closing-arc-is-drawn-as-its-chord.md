---
id: a-closing-arc-is-drawn-as-its-chord
kind: issue
title: a loop closing on a tangent_arc_to(Start) is previewed with its closing arc drawn as a straight chord
status: open
opened: 2026-12-13
priority: P2
cost: M
---


## Finding

Found while fixing PR 9033's delta review 2. A slot drafted in the profile
editor, `at (20, 15)`, `line_to (40, 15)`, `tangent`, `tangent_arc_to
(40, 25)`, `line 20 mm`, `tangent`, `tangent_arc_to Start`, lands. Its
`sketch::preview` loop spans x 20..45 mm. The right cap, an inner arc,
bulges to 45 as it should, but no point lies left of x = 20: the closing
arc's interior points are not in `PreviewLoop::points`.
`PreviewLoop::drawn_on` then closes the loop by repeating the first point,
so the viewport draws the left cap as its chord (20, 25)–(20, 15), and the
pick index measures against that chord too.

Seen through `pane::profile::drawn_alone` (a loop placed against as the
preview draws it). The test there,
`a_circle_added_beside_a_hole_with_an_arc_clears_the_arc`, uses a D whose
arc is not the close, so it does not cover this.

Wanted: a loop closing on an arc is drawn with the arc. Check the
`replay_drawn` flattening of the closing leg in `crates/viewer/src/sketch.rs`.
Either the closing leg's points belong in `points`, or `drawn_on`
flattens them.
