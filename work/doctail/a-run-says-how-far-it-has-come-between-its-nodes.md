---
id: a-run-says-how-far-it-has-come-between-its-nodes
kind: unit
title: A run says how far it has come between its nodes, and the viewer shows it
status: closed
opened: 2027-01-02
priority: P1
cost: M
parent: a-long-operation-reports-no-progress-and-cannot-be-cancelled
branch: doctail/run-progress
closed: 2027-01-02
pr: 12509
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

## Closed

2027-01-02, PR 12509. `Underway::how_far` and `Underway::running` answer from
any thread, and the toolbar says both after Cancel once a run has gone on for
a glance. The count is of nodes, so one long feature does not move it:
progress and a stop inside an operation are the parent's.
