---
id: a-right-body-stays-faded-in-a-drag-of-another
kind: issue
title: A body that is right again stays faded while another is dragged
status: closed
opened: 2026-12-25
priority: P3
closed: 2026-12-25
pr: 11194
---


Found by a sweep of the rows on what a frame shows of each node
(`sweep_acts_that_leave_every_node_its_place`, seed 29, 2026-12-25).

A slow block is edited, and is drawn faded while it is worked out. Another
body, slower than a frame, is then dragged. The block's new body comes in with
a run that a later edit has replaced, and it is drawn faded, though it is what
the document says. That lasts for as long as only replaced runs are seen: with
an edit in every frame, for the whole drag (19 of 19 frames in a test over the
paced seam); with one in every second or third frame, for one frame at most.
`ThreadEvaluator::poll` (`crates/viewer/src/evalseam.rs`) hands out a run that
was given up before the live one's state, so by reading it the same holds over
the threads. That was not measured.

It needs a block that was faded when the drag of the other began.

**The cause.** `Drawn::await_nodes` (`crates/viewer/src/app/drawn.rs`) keeps
every mark while the landed run is an overtaken one, since such a run does not
say whether the document's own would leave a node as it is.

**What does not cure it.** Taking the mark off a body that is out of date by
less than half a glance: in a drag of the marked body itself, each new body is
that young and out of date all the same, and the mark blinks
(`a_drag_of_a_slow_body_draws_each_one_it_finished`).

**What would.** The live run's own state, seen beside the replaced run's last
word: it knows which nodes it has taken over, so the landing says itself
whether a node is still owed. That belongs with the work on how a drag's runs
end (`ux/a-drags-run-ends`), where an older run's body stands in the newer
landing. Comparing the two documents under the node would do too, but has to
follow variables, definitions and parts, and an edit that it misses draws an
old body plain, which is worse than this.

**Why P3.** The mark says too much and never too little, and only in a drag of
another body with an edit in every frame.

## Closed (2026-12-25)

A frame takes the newest run's state first, and what an older run finished
beside it (`EvalSeen::older`). The landed run is then the document's own and says
itself what it owes, so the other body is not marked.
