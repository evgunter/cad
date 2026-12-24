# Design question: what the window shows while part of the document is still being worked out

Read `docs/prompts/designer.md` in full first. It is binding. Work from
`origin/main`, on nothing else, and push no branch except scratch code of your
own that you want to keep. Do not look for another designer's report: you are
told of it later, if there is a round.

## The problem

A document holds a slow operation, and the person goes on working beside it. A
new extrude of a separate profile takes milliseconds to compute, and is drawn
only once the slow operation has finished: 3 to 5 s in two small documents, and
as long as the operation takes in a larger one. Ev asked for this to stop (the
**Wanted** line of `work/ux/an-expensive-operation-makes-unrelated-actions-slow.md`):

> an action costs what it changes. An edit that no expensive node reads should
> show its result about as fast as it would in a document without that node,
> whether the expensive node has finished or is still running.

The first half, a node that has finished, is done (PR 10305). The row for the
second half is `work/ux/a-cheap-result-waits-for-the-slow-one-beside-it.md`,
with measurements and a list of what it touches.

**What needs deciding:** while part of the document is still being worked out,
what does the window say about the rest of it, and what is each thing on the
screen a picture of? That covers the bodies in the view, the tree, the
properties, the checks' badge, what can be picked and measured, and export. The
page rule in the way is "current or absent, never behind"
(`crates/viewer/GUI-DESIGN.md`). It is about results, and it was written when a
document had one.

## Where to look

- `crates/viewer/src/session.rs` (`DocSession::land`, `submit`, the committed
  and the shown evaluation, the drag's own previews) and
  `crates/viewer/src/evalseam.rs` (the workers, what a stopped run keeps).
- `crates/editor-core/src/eval/mod.rs` (`evaluate`, the schedule's levels, the
  `CancelToken`, the memo and its content keys, `Evaluation` and its answer for
  a node that did not run).
- `crates/viewer/GUI-DESIGN.md` and `crates/viewer/README.md`; DESIGN's clauses
  on evaluation, on the product, and on what a check at rest is asked of.
- `work/doctail/a-long-operation-reports-no-progress-and-cannot-be-cancelled.md`:
  an operation cannot be stopped part-way today.
- Branch `ux/checks-off-the-window`: the checks of a landed result move to a
  worker of their own, with a badge that says so while they run. Take it as
  landed.

Try it in the app where that helps you: `scripts/` and the viewer's tests show
how a headless window is driven, and the row names two documents that are slow.

## What to send

The report that `designer.md` section 5 asks for, at most 150 lines, by
`send_message` to the session that made you (`@parent`), whole and in one
message. Say what a person sees, moment by moment, in one worked example: a
plate whose slow boolean is running, a value typed on an extrude beside it, and
then a value typed on something that the boolean reads. Say which model you run
on nowhere in it.
