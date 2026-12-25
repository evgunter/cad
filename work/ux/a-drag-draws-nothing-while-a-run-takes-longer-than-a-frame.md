---
id: a-drag-draws-nothing-while-a-run-takes-longer-than-a-frame
kind: issue
title: A drag draws nothing until it pauses where the evaluation takes longer than a frame
status: open
opened: 2026-12-24
priority: P1
cost: M
refs: [a-cheap-result-waits-for-the-slow-one-beside-it, 10449]
---


## What a person sees

Dragging a value in a document whose evaluation takes longer than a frame draws nothing until the
pointer rests. A 400-sided profile cut by a bore, and a union of 12 touching blocks, each evaluate
in 17 to 33 ms after an edit. In 2 s at 60 frames a second (release build, 4 cores, single runs):

| | A new value on every frame | on every second frame |
|---|---|---|
| 400 sides | 2 pictures | 59 |
| 12 blocks | 4 pictures | 59 |

## Where it is

`crates/viewer/src/evalseam.rs`, `ThreadEvaluator::submit`: a new request cancels the run that the
worker holds, and `poll` drops what a waiting request supersedes. While requests come faster than
one run takes, none ends. That is the promise made for an edit during a long run, whose old answer
nobody wants; in a drag every run is one that the next move replaces.

## The two causes

What decides is how long the steps before the last one take, and not the
whole run: a run that a move replaces finishes the step that it is in, and
begins no other.

- **The run given up.** Where the steps before the last take longer than
  the time between two moves, no run begins the last, which is the one that
  is drawn. Shown with a held step and no clock
  (`crates/viewer/tests/a_drag_is_drawn.rs`).
- **The run that ends behind a newer one.** `DocSession::land_overtaken`
  dropped every run older than the landed one, and the newest lands as soon
  as a cheap first step of it settles. In a drag of 2 s over a union of 12
  blocks, 25 to 27 whole runs ended and were dropped so, and none was
  drawn.
