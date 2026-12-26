---
id: deleting-a-cut-in-a-chain-leaves-the-next-cut-reading-it
kind: issue
title: deleting a cut from a chain leaves the next cut reading the deleted one
status: dispatched
opened: 2026-12-24
priority: P1
cost: E
branch: doctail/delete-hands-over
---

**What is wrong.** In a plate cut by one hole after another, the delete
gesture on an early cut's tool deletes that cut and leaves the next cut
reading it. The next cut refuses (`UnresolvedRead`), and everything after
it has no value. DM6 (`crates/editor-core/REFERENCES.md`) says that each
reader is handed to the body that the deleted node continues. Seen by
running it, in the kernel and through the viewer's session (branch
`perf/probe-insertion`, case C2). The same happens to a fillet put into
the chain and then deleted, which the module docs say returns the
document to what it was.

**Why** (read in the code). In `fate`
(`crates/editor-core/src/continuation.rs:704`), `hand` gives a rewritten
`From` seat. A `Subtract` with spelled tools and no lost seat passes the
filter at `:725`, so it takes the branch for lists, which returns one
`SetMembers` of the tools. The `From` rewrite in `seats` is dropped.

**Done when** a middle cut of a chain is deleted by the gesture, on its
tool and as an inserted fillet, and the chain builds. Both a rewritten
`From` and a lost tool in one step need their edits.

**Beside it.** The viewer's button names what goes ("Delete copy 4 of
Extrude and 1 dependent feature"), and nothing in the plan said that the
next cut would be left broken.

Filed by the PERF orchestrator.
