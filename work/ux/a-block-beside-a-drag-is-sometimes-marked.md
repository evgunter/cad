---
id: a-block-beside-a-drag-is-sometimes-marked
kind: issue
title: On a loaded machine a block that a drag does not reach is sometimes marked for a moment
status: open
opened: 2026-12-25
priority: P3
---

## What a person sees

One body is dragged and another, which the value does not reach, takes the
look of a body that is out of date, though it never was.

The review of PR 11194 saw it in 5 of 14 drags with that change and in 7 of
14 without it, in an unoptimised build with a release build beside it. So the
machine was loaded, and how often it comes on one that is not is not known.

## Likely cause, not shown yet

A run is mostly seen before it has handed out what it takes from the kept
results (`pncad::document::evaluate_kept`). The block is then owed in the
state that lands, though its result is there, and where that lasts for longer
than a glance (`app::drawn::GLANCE`) it is marked.

## What would show it

A row over the paced evaluator that lands such a first state of each run of a
drag, for longer than a glance, and asks that a body whose result is kept is
not marked.

## Read 2026-12-26 (nothing run)

Does the first state have to last longer than a glance for the mark to come?
No: `Drawn::await_nodes` (`crates/viewer/src/app/drawn.rs`) does not count from
when that state landed. A node that the landed run still owes is out of date
"from when the document was changed after it, however late it came in": its
clock is when the first document after its last body's run was shown (`shown`).
`marked` takes it in the same call if that is a `GLANCE` ago.
So one state that owes the block for one frame is likely enough, wherever the
run landed 0.2 s or more after that change. A loaded machine makes that
common, and the document's changes during a drag keep the clock early.
This changes the row to write: it needs a first state that lands late, and not
one that stays. The two ends for a repair are the state (hand out what is kept
before anything is seen) and the clock (a node whose kept result still serves
is not behind).
