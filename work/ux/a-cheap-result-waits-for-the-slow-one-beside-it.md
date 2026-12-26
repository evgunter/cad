---
id: a-cheap-result-waits-for-the-slow-one-beside-it
kind: issue
title: A result that is ready is not drawn until the slowest operation beside it has finished
status: closed
opened: 2026-12-24
closed: 2026-12-25
pr: 10950
priority: P1
---

## What a person sees

With a slow boolean still running, an extrude of a separate profile is not drawn until the boolean
has finished, though the extrude itself takes milliseconds. Ev's **Wanted** line on
`work/ux/an-expensive-operation-makes-unrelated-actions-slow.md` asks for it: "whether the
expensive node has finished or is still running".

Measured (release build, 4 cores, single runs, so to about a factor of two): a value typed on the
new extrude while the operation ran, from the typing to the picture.

| Document | On main `a1375b37b` | With a stopped run's work kept (`ux/unrelated-edits`) |
|---|---|---|
| a bar with one crossed bore | 11.5 s | 4.5 s |
| a plate with 36 holes | 7.6 s | 3.3 s |

Main ran the operation twice. What is left is one run of it, and all of that is this row's. Both
operations are the document's own: one inside a part is still run again by each edit
(`work/ux/an-edit-throws-away-a-parts-finished-work-when-it-stops-the-run.md`).

## Where it is

`DocSession::land` (`crates/viewer/src/session.rs`) takes only a run that completed, and
`evaluate` answers once, at its end. An operation cannot be stopped part-way
(`work/doctail/a-long-operation-reports-no-progress-and-cannot-be-cancelled.md`), so the edit's own
run starts after the slow operation of the one before it has finished.

## What it has to decide

It changes what a landing is, so it wants a design first. While part of the document is still
running:

- **The picture** draws bodies of two moments: the new extrude, and either the slow node's last
  body or nothing in its place. The page rule is that a result is "current or absent, never
  behind" (`crates/viewer/GUI-DESIGN.md`), and an older body is behind.
- **The product** is every copy together, so it has no value until the slow one has: no gather, no
  at-rest answer and no export. The badge would have to say it is pending, as it does for the
  coincidence door.
- **The tree and the forms** read one evaluation. A node that has not run yet reads the same today
  as one the run was cancelled before.
- **Order**: the schedule runs in levels, so an unrelated cheap node in a later level waits for a
  slow one in an earlier level even inside one run.

## Where it stands (2026-12-24)

The design is settled (PR 10449, `crates/viewer/GUI-DESIGN.md` GQ2 and GQ6), and two of its four parts are on main: a node starts once what it reads has settled (PR 10701), and a pane asks for the results that it reads by naming their nodes (PR 10755). Neither changes what a person sees of a run. What is left is the picture that is drawn as results come in, with a body's last picture held meanwhile (`ux/as-it-settles-picture`), and one store of results per open document, with the parallel schedule on in the viewer (`ux/as-it-settles-kept`).

**2026-12-25**: the store of results and the parallel schedule are on main too (PR 10917). What is left is the picture (PR 10950).

## Closed (2026-12-25)

A run lands as far as it has got, once a frame, until it is whole. The extrude of a separate
profile is drawn as soon as it is worked out, and a body that is being worked out again keeps its
last picture, faded and named once it has been out of date for 0.2 s (GQ2 and GQ6). PR 10950. The
block beside a 100-sided cut of 1.0 to 1.2 s is drawn 113 times in a 2 s drag, where it was drawn
at the end alone. What a drag of the slow body's own inputs shows is
`a-drag-draws-nothing-while-a-run-takes-longer-than-a-frame`.
