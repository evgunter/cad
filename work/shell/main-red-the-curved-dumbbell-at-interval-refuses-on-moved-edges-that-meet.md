---
id: main-red-the-curved-dumbbell-at-interval-refuses-on-moved-edges-that-meet
kind: issue
title: Main red at ε 1e-6: the curved dumbbell at Interval refuses MovedEdgesMeet, where its row expects the caps' boundaries to cross themselves
status: closed
opened: 2026-12-24
priority: P1
closed: 2026-12-24
---

`sweep::all shell_cavity_embedded::the_curved_dumbbell_waits_on_the_offset_door_at_interval`
(`crates/sweep/tests/shell_cavity_embedded.rs:308`) is red on main at ε 1e-6.
Seen alone on main `411d03e633c` (probe 51666985610, 2026-12-24), and before
that in the hosted run of PR 10667, whose diff does not touch the shell.

The row expects `ShellError::NotValid` with two `LoopCrossesItself` at that ε.
It gets `Face { error: MovedEdgesMeet { edge, other } }`: the offset door now
refuses the caps' eroded arcs that cross, before the body is built.

**The likely cause, not traced:** PR 10381, which brings `MovedEdgesMeet`
and merged at 20:46Z that day. If so the new answer is the more exact one, and
what the row owes is its arm for 1e-6.

**Done** when the row is green on main at 1e-6, 1e-9 and the least ε, with the
cause named. (Filed by the LOFTMATCH orchestrator)

## Closed

The cause is PR 10381, as supposed: the offset door reads whether two moved
edges meet anywhere but at a corner they share, and refuses `MovedEdgesMeet`
before it builds the caps that cross themselves. The row expects that at 1e-6.
