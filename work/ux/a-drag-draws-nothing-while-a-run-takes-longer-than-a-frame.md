---
id: a-drag-draws-nothing-while-a-run-takes-longer-than-a-frame
kind: issue
title: A drag draws nothing until it pauses where the evaluation takes longer than a frame
status: closed
opened: 2026-12-24
priority: P1
cost: M
refs: [a-cheap-result-waits-for-the-slow-one-beside-it, 10449]
closed: 2026-12-25
pr: 11194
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

## Measured again (2026-12-25, with PR 10950)

The two documents were rebuilt at several sizes, since the originals are not recorded, and their
runs take longer than the 17 to 33 ms above at the same counts. Pictures in 2 s at 60 frames a
second, a new value on every frame:

| Document | One run | Whole runs alone | With PR 10950 |
|---|---|---|---|
| 20, 30, 40 sides, bored | 21, 26, 32 ms | 0 | 117, 114, 80 |
| 60 sides, bored | 46 ms | 0 | 1 |
| 100, 200, 400 sides, bored | 79, 198, 557 ms | 0 | 1 |
| 3, 4 touching blocks | 30, 42 to 58 ms | 0 | 116, 73 |
| 6, 12 touching blocks | 71, 159 ms | 0 | 1 |

So the run lengths above are drawn. **From about 45 ms a run, a chain still shows its last finished
picture, faded, until the pointer rests.** A move gives up the run in flight, which begins no
further step, so the last step of a profile, an extrude and a cut is begun only if all before it
settles between two moves (`ThreadEvaluator::submit`, `crates/viewer/src/evalseam.rs`). The unit is
`ux/a-drags-run-ends`, by the design in `a-copy-trails-its-body-by-an-edit-during-a-drag`: one
older document at most is carried to its end beside the newest, and never delays it.

## Closed (2026-12-25)

There were two causes. A run given up finishes its step and begins no other, so with slow steps
before the last one no run of a drag reached its end: the oldest now goes on beside the newest
(`ThreadEvaluator::submit`). And a whole run that ended behind a newer landing was dropped, 25 to 27
of them in one drag of 12 touching blocks: its bodies now stand in for what the landed run owes
(`DocSession::fill_in`). `app::drive::drag_rate` measures it, and PR 11194's body has the figures.
What the older run costs the newest on a machine with few cores is
`a-drags-older-run-takes-cores-from-the-newest`.
