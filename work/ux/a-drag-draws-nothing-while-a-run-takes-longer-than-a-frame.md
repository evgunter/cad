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

## What would help

Letting a drag's run end when it is about to, and drawing it, as an index that a newer run overtook
is drawn (`PickCache::take_arrived`). What a run may cost before it is cancelled is the
question: a drag of a slow body must not wait behind a run of seconds.

`a-cheap-result-waits-for-the-slow-one-beside-it` reaches most of it: with each
node's answer handed on as it settles (PR 10449), a cancelled run has drawn what
it had finished. What is then left is one node that alone takes longer than a
frame. Measure again when that has landed, before anything is built here.
