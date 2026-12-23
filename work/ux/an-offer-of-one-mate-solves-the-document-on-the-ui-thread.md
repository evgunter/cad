---
id: an-offer-of-one-mate-solves-the-document-on-the-ui-thread
kind: issue
title: the offer of one mate for two refused solves the whole document on the UI thread: 0.9 s beside the die
status: open
opened: 2026-12-23
priority: P2
cost: H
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
