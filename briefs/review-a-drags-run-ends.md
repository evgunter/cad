# Review: one of a drag's runs goes to its end (`ux/a-drags-run-ends`)

Read `briefs/review-common.md` first. The PR and its head are in your prompt. It builds on PR 10950 (each result drawn as it settles) and PR 10917 (results that outlive a run).

**What it is for.** While a value is dragged, each move gave up the run in flight, which finishes the step it is in and begins nothing more. So where the steps before the last one take longer than about two frames together, the last step of a chain (profile, extrude, cut) never began, and the picture stood still until the pointer rested: 1 picture in 2 s from about 45 ms a run. Here one older run of the drag is carried to its end beside the newest. The rows are `work/ux/a-drag-draws-nothing-while-a-run-takes-longer-than-a-frame.md` and `work/ux/a-copy-trails-its-body-by-an-edit-during-a-drag.md`, whose text holds the rule that two designers agreed on. The ratified rules are GQ2 and GQ6 of `crates/viewer/GUI-DESIGN.md`.

## Claims to try to break

Beside the ones in the PR's body. Say of each: held or broken, and how you tried.

1. **The older run never delays the newest.** The time from the last move to its picture, in a chain, in a wide document and in one with a step of seconds, on 1, 2 and 4 cores, against the base. Look for a node whose two places at work are held by older versions while the newest waits.
2. **One older document at most is carried, and it ends.** Count the runs alive in a long drag, their threads and their memory. What becomes of the older run at the release, an undo in the middle, Cancel, a typed edit, another document opened, the window closed, and a drag that changes to another value?
3. **The picture only gets newer.** No body goes back to an older value, no two edits are mixed in one body, and nothing of an older document stays once the newest is in. Rehearse the orders in which runs, steps and indexes can end; a run between the two that ends first is one of them.
4. **An older run's body is a picture and nothing else.** No tool, pick, form, check, badge, export or measurement takes it for the document as it stands. PR 10950's README lists the readers; go through them for a landing of the older run.
5. **The marks**: in a drag with runs of 0.5 s a body goes faded once, stays so through each new picture, names the node that it waits for, and is plain again with the last move's picture. None blinks.
6. **A committed edit is as before**: it gives up everything older, and nothing runs that nobody wants.
7. **The window's thread**: the median and the longest frame of a drag, at 5 bodies and at 200, against the base. More landings cost more frames; say how much.

## What I would like your judgement on

- Whether the rule is in one place, or half in the seam and half in the session.
- Whether a simpler rule would do as well. Name it, and what it would lose.
