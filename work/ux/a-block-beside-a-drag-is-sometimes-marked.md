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
