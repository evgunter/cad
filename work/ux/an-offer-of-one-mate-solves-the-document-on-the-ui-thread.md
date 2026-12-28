---
id: an-offer-of-one-mate-solves-the-document-on-the-ui-thread
kind: issue
title: Investigate whether the 0.9 s offer of one mate for two refused can leave the UI thread, or solve less
status: open
opened: 2026-12-23
priority: P1
cost: M
---

## Finding

Found by the review of PR 9796. Two mates refused together are judged for
the one mate that says both when the panel first draws the refusal
(`DocSession::one_mate`), and that judgement solves the changed document
(`DocSession::bundle_judged`, `crates/viewer/src/session.rs`) in the
frame. Beside the demo tour's composed die, with two tubes, in a release
build:

| | time |
|---|---|
| the refusal alone, which is all main drew | 3 ms |
| the offer, once per refused draft and landed document | 0.9 s |
| a pair that lands: its evaluation from nothing, as it was | 1.98 s |
| a pair that lands: its evaluation from the landed run, as it is | 0.88 s |

So a person waits 0.9 s once for a refused pair, and about 1.1 s less than
before for one that lands. On two blocks and four copies it is 53 ms. It is
paid once more when a drag of another value lands with the draft held. The
evaluation costs this with every node but the copy reused.

Accepted at the review: a refused pair is rare, and the landing one gained
more than it costs.

## Fix

Either is a way out:

- **Evaluate only what is read.** The judgement reads the poses of two
  placements. PR 9836 brings an evaluation that runs only what its reader
  reads.
- **Judge it off the UI thread** and draw the button when it answers. PR
  9783 brings a service that tries an act there.

## 2026-12-26: P1, to investigate and not yet to fix

Ev, in chat: raise it, phrased as "investigate this" rather than "fix
this", because a fix that turns out really complicated should be
deferred. It was P2, under the title "the offer of one mate for two refused solves the whole document on the UI thread: 0.9 s beside the die". The cost is the investigation's (it was H).

The row asks for the time to be measured again and traced to its cause,
and for the size of each cure to be known. Any fix named above is a
lead, and not the task.

- **A simple cure** is made, and closes this row.
- **A really complicated one is deferred**: what was found goes into a
  row of its own for the fix, which cites this section, and this row
  closes on it.

## Read 2026-12-26 (nothing run)

What the judgement reads: of the solve that `DocSession::way_out` asks for,
only the edited placement's own pose (`stood.copies.get(placement)`), which
`OneMate::find` holds against the two mates.

What it runs: `DocSession::stood` (`crates/viewer/src/session.rs`) runs the
whole scratch document (`try_out`) where the landed run is whole. The
evaluation of only what is read is already in the tree
(`editor_core::eval::evaluate_reads`, through `DocSession::read_run`), and
`stood` uses it already where the landed run is part of one.

What stands in the way of using it here: `way_out` asks through
`bundle_judgement`, a memo per op shared with the door and the press.
`Stood` answers every copy's pose, the picture composes the copies from its
evaluation, and the press lands with what it kept (`Stood::_tried`).
`read_run` takes a prior run and no `KeptResults`. So a narrow run for the
offer likely moves some of the 0.9 s to the press, and is not the memo's
answer.

Next step: measure `read_run` of the one placement on the die. The table does
not say how much of the 0.9 s is outside what that placement reads.
