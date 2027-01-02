---
id: the-viewer-has-no-sketcher
kind: issue
title: The viewer has no sketcher: a profile is drawn, but a person cannot relate its pieces or give it dimensions
status: parked
opened: 2026-12-23
priority: P1
cost: X
points: 20
blocked_on: [a-sketch-has-no-constraint-solver]
refs: [the-sketcher-guesses-relations-mirrors-and-trims]
---

Moved from DOORS on 2026-12-26 with its id, and re-cut to Ev's answer on
PR 11481. `crates/viewer/GUI-DESIGN.md` G2: sketching is the profile
editor, and not a document of its own.

## What, in the first version

- A clicked number is sketched and a typed one is not.
- Pick one or two pieces, and choose a relation or type a dimension.
- Sketched, held, fixed and in conflict are told apart at a glance.
- Adding a relation lets go of the fewest held numbers it needs, and never
  a typed one.
- Drag a loose or held point. It previews, commits on release as one edit,
  and stops where the way stops.
- A refusal lights the numbers or the relations it names.
- A sketched number is shown with its value. Today the variables list
  leaves out a named one (`listed` in `crates/viewer/src/props.rs`), and a
  formula that reads an unnamed one shows it as having no value
  (`shown_formula`, there).

20 points: two hard rows (the picks and the tones; the drag) and a medium
one (the refusals), by the shape of the profile editor's earlier rows.

## Done when

The slot and the triangle of PR 11481 can be drawn, related, dimensioned
and edited with the mouse alone, but for typing numbers.
