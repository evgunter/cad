---
id: an-expensive-operation-makes-unrelated-actions-slow
kind: issue
title: One expensive operation, such as a boolean, makes every other action slow, even an extrude of an unrelated profile
status: closed
opened: 2026-12-23
priority: P0
branch: ux/unrelated-edits
cost: H
closed: 2026-12-24
pr: 10305
---


## Report

From Ev (in chat, 2026-12-23): with an expensive operation in the document, such as a
boolean, even totally unrelated actions, like extruding an unrelated profile, take a long time.

Ev, asked when: **it was slow long after the boolean had finished.** So the boolean being cancelled
or still running (1 and 2 below) does not explain the report. Look at 3 first, and at whether the
boolean really is reused from the memo after an unrelated edit.

**Wanted:** an action costs what it changes. An edit that no expensive node reads should show its
result about as fast as it would in a document without that node, whether the expensive node has
finished or is still running.

## Where it may come from

Read from the source on main `6b0fa165f2`; **nothing here is reproduced or timed**. The evaluator
already reuses finished nodes whose content key has not changed (`evaluate`,
`crates/editor-core/src/eval/mod.rs`), so these are the places that still charge an unrelated edit:

1. **An edit made while the boolean runs throws its work away.** A submit cancels the run in
   flight and starts the new document (`crates/viewer/src/evalseam.rs`, "CANCEL AND RESTART").
   Cancel is checked between nodes, so a boolean already started runs to its end first. The memo is
   then primed only from a *completed* run (`run_once`, same file), so the finished boolean in the
   cancelled prefix is dropped and computed again. Each further edit repeats that.
2. **Nothing lands until everything has run.** `DocSession::land` (`crates/viewer/src/session.rs`)
   refuses a run that is not completed, so a cheap new extrude is not drawn until the boolean
   beside it has finished.
3. **Each landing reads the whole product.** `land` gathers the product and calls
   `run_checks_at_rest_on` over all of it. With the boolean memoized, an unrelated edit may still
   pay for checks of the boolean's body. The pick index, the coincidence door and the clearances
   are also asked for at a landing; they hold memos of their own, and how much those save here is
   not known.

## First step

Time it, in a document with one slow boolean and a separate profile: extrude the profile (a) after
the boolean has landed and (b) while it is still running, and split the time by stage (evaluation,
gather and checks, door, clearances, index). Case (a) is the one reported, and points at 3; case
(b) points at 1 and 2, which are worth fixing but are not this report.

For 1, keeping the finished nodes of a cancelled run as the next run's memo looks like the
smallest change: the prefix's results are keyed by content like any other. It would not make a
cancelled run anyone's picture.

## Closed (2026-12-24)

PR 10305. What a landing reads off a body is kept with the body: its gather, and whether its pieces can be counted. An extrude beside a finished boolean is drawn in 16 ms, where it took 1.4 s, and an edit made while the boolean runs no longer throws its work away.

What is left of the wish has rows of its own, each P1: `a-cheap-result-waits-for-the-slow-one-beside-it`, `a-landings-checks-run-on-the-windows-own-thread` and `the-coincidence-door-proves-everything-again-after-every-edit`.
