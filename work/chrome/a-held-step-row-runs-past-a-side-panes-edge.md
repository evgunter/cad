---
id: a-held-step-row-runs-past-a-side-panes-edge
kind: issue
title: A held point step's row runs past a side pane's edge
status: closed
opened: 2026-12-04
closed: 2026-12-04
branch: chrome/driven-shape
pr: 8174
priority: P1
cost: E
---

A profile editor's held step was drawn as one `ui.horizontal` that did
not wrap (`crates/viewer/src/pane/profile.rs`, `step_rows_ui`). The row
held the step's index, its four step controls, the verb picker, the
target picker (`crates/viewer/src/widgets.rs`, `target_fields`, 152
points wide), and then the arguments with their written-unit pickers
(`point_args`, `number_arg`).

In the 1600 × 1200 harness, the Properties pane is about 544 points
wide and the arguments started about 412 points in. That left about
132 points for two fields and a picker. The review of PR 8174 measured
the overflow at both the harness window and the app's default window
(1280 × 800):

- At 1280, the `line_to` rows' `y` fields and unit pickers were not
  painted, even over plain numbers.
- At 1600, the circle's `radius` value ran past the pane's edge.

(An earlier draft of this row quoted the picker at 1594–1605 against a
clip of 1600 "with plain numbers". That figure was the base's row with
a driven x, `x = w`, not a literal row.)

Closed by PR 8174:
- A held step's arguments are drawn on their own line or lines under
  the step's controls (`ui.horizontal_wrapped`).
- A held field's room is that line's whole width, so a field the line
  has no room left for goes onto the next line before its expression is
  cut.
- `every_held_row_fits_the_pane_and_an_ordinary_expression_is_said_whole`
  (`crates/viewer/src/app.rs`) holds both windows to it.
