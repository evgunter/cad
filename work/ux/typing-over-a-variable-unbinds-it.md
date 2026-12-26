---
id: typing-over-a-variable-unbinds-it
kind: issue
title: typing a number into a field that reads a variable replaces the variable, which stays behind unused, instead of changing it
status: open
opened: 2026-12-13
priority: P2
cost: E
design: true
---


## Finding

Driven (exploratory drive 2):

```text
click "Add feature"
click "New profile"
click "Add rectangle loop"
click "Extrude*"
click "Zoom to fit"
click "name…"
type "depth"
key Enter                      # distance reads "= depth = 0.003 m"
clickat 1000 633               # the distance field
key A ctrl
type "0"
key Enter
```

The extrude fails (the part vanishes to its outline) and its row now
reads `distance = 0 m`: the field no longer reads `depth`. The variable
stays in the list as `depth = 0.003`, read by nothing. Typing `depth`
into the same field binds it again. A person who drove a dimension
from a variable and then typed a trial value into the dimension has
cut the link without being told, and the next edit of the variable
moves nothing.

(The failure itself reads "the extrude op refused: the extrusion has
no definite length across the sketch plane (it is in-plane or
sliver-thin). Recourse: move the geometry", for a depth of 0:
`a-failure-reads-in-kernel-vocabulary`.)

## Design question

Whether typing a value into a bound field changes the variable (as
`edit depth` does), asks, or unbinds and says so ("distance no longer
follows depth"). Either way the row should not silently drop the
binding.

## Read 2026-12-26 (nothing run)

- The unbinding is written down as intended: the doc comment of
  `DocSession::set_slot` (`crates/viewer/src/session.rs`) says "the slot reads
  a literal of it, whatever it read before. A number over an expression
  replaces the expression". Only a drag over one is refused
  (`DocSession::begin_gesture`).
- After the edit, `offer_after` opens an offer to read a variable of EQUAL
  value (`DocSession::offered`). A trial value differs from the old variable's,
  so that offer does not name it, and nothing on this path says what the
  slot read before.
- `set_slot` has the slot's old read in hand before it commits
  (`committed_doc().slot(node, slot)`), so any of the three answers above can
  be decided there. The same number typed with its unit goes through
  `set_slot_expression`, which would need the same.
