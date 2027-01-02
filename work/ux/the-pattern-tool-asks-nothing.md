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

## Met by a drive of assemblies (2026-12-23)

Driven at 1280×800 on main `42c927aa7`: a row of six holes in a bar, 20 mm
apart. Still so, and three things more.

- **The spacing cannot be typed as a spacing.** The row is `slide along x
  value = scalar(k) * 8 mm`. A click on it and `20`, Enter, as for any other
  number, is refused: "the edit was refused: k would yield Place 1, which
  reads none of the binder's indices. Recourse: yield a variable that reads
  the binder's index, or read Place 1 outside the binder". A
  person has to write `scalar(k) * 20 mm`.
- **The count is behind `edit k`**, which puts the keyboard in `count of k`
  among the variables. Found at the second try.
- **Nothing seems to happen at Commit** where the source is a cutter drawn
  into the bar: all its copies are inside the bar
  (`a-body-inside-another-cannot-be-seen-or-picked`).

Once written, a change of 6 to 8 members and of 20 to 14 mm gives the right
holes each time.

```text
# after Extrude of the circle by -8 on the bar's top
click "Combine"
click "Pattern tool…"
settle
click "Commit pattern"
settle
clickat 1060 340                 # the x slide's value
settle
type "20"
key Enter
settle
dump
```

## Read 2026-12-26 (nothing run)

- The spacing is no longer a fixed 3 mm: `pattern_op`
  (`crates/viewer/src/pane/create.rs`) measures the body with
  `DocSession::step_clear_of`, and `combine::row_spacing` rounds that up to one
  significant figure in the working unit. So the step is scaled to the body
  already; it is not scaled to what the body sits on.
- The count (`PATTERN_COUNT`, 4) and the axis (`STEP_ALONG`, x) are still
  constants, and the form still offers only `rule` and `output` before commit.
- `pattern_op` passes `linear_op` and `circular_op` the output, count, axis
  and step, and no label. What names the node after that was not traced.

## Seen again by the daily UX drive (2026-12-26)

A circular pattern (`click "circular"`, `click "fused"`, `click
"Commit pattern"`) of one 3 mm hole cutter drawn on a revolved flange's
face, 11 mm off the flange's axis, turns the four copies about a fixed
axis of the space and not the flange's: two of them stand half off the
flange's rim. A bolt circle needs the axis to be the one the part was
revolved about, and nothing in the form asks.
