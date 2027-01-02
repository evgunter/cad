---
id: a-run-says-how-far-it-has-come-between-its-nodes
kind: unit
title: A run says how far it has come between its nodes, and the viewer shows it
status: open
opened: 2027-01-02
priority: P1
cost: M
parent: a-long-operation-reports-no-progress-and-cannot-be-cancelled
branch: doctail/run-progress
---

## What

The half of its parent that waits on nothing. A run over a document knows
which of its nodes have settled and which run (`Underway`, seen through a
`RunWatch`), and neither a caller nor a person is told how far that is:
the toolbar says "evaluating…" for a second as for ten minutes.

Progress and a stop inside one operation stay with the parent, which waits
for `work/scalar/work-is-counted-in-one-unit-where-it-is-done.md`.

## Done when

- A run in progress answers, from any thread, how many nodes have settled of
  those that it was asked for, and which run now.
- The toolbar says both beside Cancel once a run has gone on for a glance, in
  the names of the recipe graph.
- The *Not yet* marks of `docs/DESIGN.md` (Cancelation) and
  `crates/viewer/GUI-DESIGN.md` (GQ2) name only what is still missing.
