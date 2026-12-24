---
id: an-edit-throws-away-a-parts-finished-work-when-it-stops-the-run
kind: issue
title: An edit made while a part is still being built starts that part again from nothing
status: open
opened: 2026-12-24
priority: P2
---

## What a person sees

An assembly places a part whose own document holds a slow boolean. While it is first built, any
edit beside it starts the whole part again, and so does each edit after it: the picture of the part
comes one full build after the last edit, however much of it was finished before. Read off the code
in the review of PR 10305, and not timed.

For an operation of the document itself PR 10305 fixed this: a run an edit stops hands the next one
the nodes it finished. A part built to its end is also carried. What is lost is a part that was
still being built.

## Where it is

- `PartStore::enter` (`crates/editor-core/src/eval/parts.rs`) carries no row evaluated while the
  token fired, and drops the evaluation inside it.
- `PartStore::evaluate_entered` runs a part's document with no prior, on purpose: what it is handed
  is the parts below it.
- A part below the one being built, already finished, goes the same way: only the top's rows are
  carried.

## What can hold it

The store of a document's results (`KeptResults`, `crates/editor-core/src/eval/resident.rs`) outlives
the run, and a slot in it is held by a node's place and its keys. A part's nodes fit it once their
place is under the part's reference and tolerance as well. So this row needs that place and the
answers below, and no second memo. A part whose build goes on when its run is given up is placed by
that run (`Place`, `InstantiatePart`), so an edit beside it no longer starts it again; what is still
lost is the part's work when the newest edit changes the part itself, or when two versions run.

## What it has to settle

- **What a stopped part leaves**: its evaluation, under its reference and tolerance, for the next
  run's build of the same reference. The next build must read the same content, which a resolver
  that answers one pin twice does not promise (`super::content_pairing` is how a dual's run asks).
- **Sharing**: a document below is built once for each document that places it, and never shared
  across two. Handing finished ones on changes what `part_evaluations` counts.
- **A dual's run** is bound to its record's build of each part (`PartRecords`), so what it is
  handed has to be bound the same way, or not handed.
- **A symbolic session** counts a part's decisions once, as it is built; a node served inside a
  part would be counted by its record.
