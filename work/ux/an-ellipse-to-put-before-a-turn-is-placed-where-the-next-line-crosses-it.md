---
id: an-ellipse-to-put-before-a-turn-is-placed-where-the-next-line-crosses-it
kind: issue
title: An ellipse_to put before a turn is placed where the line after the turn crosses it
status: open
opened: 2026-12-24
priority: P3
cost: E
---

`sketch::placed` (`crates/viewer/src/sketch.rs`) tries a new step at a
list of placings and writes the first that adds no refusal. For an
`ellipse_to` put before a `turn` it finds none, writes the first, and the
row shows a profile that crosses itself.

The loop is `at (0, 0)`, `line_to (0.01, 0)`, `turn 90°`, `line 0.01`,
`line_to` the start, with the new step before the turn. It is placed as a
half ellipse to (0.0125, 0.005), centred on the middle of that chord,
`along` +x with `factor` 2, counterclockwise. It ends heading at 173°, so
the line after the turn heads down, through the arc's beginning.

The refusal is right. It was hidden while no profile could hold an ellipse
arc beside another leg. The other way round between the same two ends the
line would head up and cross nothing, but each placing turns the arc's end
and its way round together, so that one is not tried.

`every_admitted_verb_is_placed_without_a_new_refusal` lists the case. It
comes off that list with this row.
