---
id: the-pattern-tool-asks-nothing
kind: issue
title: the pattern tool asks no count, spacing or direction, lands as an unlabelled Place and a Union, and leaves the source's face selected
status: open
opened: 2026-12-13
priority: P2
cost: M
design: true
---


## Finding

Driven (exploratory drive 2), the steps in
`a-row-of-holes-lights-the-checks` up to `Commit pattern`.

- **It asks nothing.** The form is `rule linear | circular`, `output
  instances | fused`, `label Place 1`, `Commit pattern`
  (`crates/viewer/src/pane/create.rs:2307`). Commit makes 4 members
  (`combine::PATTERN_COUNT`) 3 mm apart along x
  (`combine::row_spacing`, `STEP_ALONG`): with a 2 mm pin at x = −3 mm
  on a 10 mm plate, the fourth member stands wholly off the plate.
  Count, step and direction are edited afterwards, which a test pins
  (`the_pattern_form_takes_no_values_and_a_rows_defaults_edit_on_its_rows`).
- **Then they are hard to find.** The count is a variable `count of
  k = 4` in the variables list. The step is in a node called `Place
  7675218c3c71`: the `label Place 1` the form showed was not applied;
  the only named node is `"Union 1"`; nothing is called a pattern. It
  is off the graph strip, and reaching it took `Find a node` → `Place`.
  Its row reads `slide along x value = scalar(k) * 0.003… = 0 m …
  0.009 m computed`, in metres, with a further line "slide along x
  value at each member: k = 0: 0 m; k = 1: 0.003 m; …".
- **After commit** the selection stays on "the side wall over piece 1
  of loop 0 step 0 of "Extrude 2"", whose `shown in viewport` is now
  unticked and which says "is not drawn: an operation reads it as a
  body, so it has no picture of its own to move"; its `Delete "…"
  and 2 dependent features` button runs off the pane's right edge.
- The selected body was not seeded: the tool opened on `none picked`
  with Extrude 2 selected, and the body had to be clicked again in the
  viewport (the loft does the same).

## Design question

Whether the form asks count and step (and direction) before commit,
scaled to the body and what it sits on, now that "minimal sensible
defaults" is Ev's rule; and whether the pattern reads as one node
named for what the author made. Plain fixes: the label field names the
node, the commit selects the pattern, a selected body seeds the pick.

If the form asks a direction, draw it with `marks::given`, before the
click and while the seat holds it
(`a-patterns-direction-pick-does-not-show-its-direction`).
