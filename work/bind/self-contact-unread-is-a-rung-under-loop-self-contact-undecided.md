---
id: self-contact-unread-is-a-rung-under-loop-self-contact-undecided
kind: issue
title: pncad: topo::SelfContactUnread, LoopSelfContactUndecided's why, is a payload rung on no curated list and has no Python word
status: open
opened: 2026-12-19
priority: P4
cost: E
---


(RESTFRONT `restfront/planar-loop-simple`, PR 9602.)
`scripts/payload-rung-sweep.py --check` names the rung; its
`DISPOSITIONS` row is `argued` non-carriage, and the argument with its
falsifier sits beside the declaration (`topo::SelfContactUnread`,
`crates/topo/src/loop_simple.rs`).

## What

`ValidationError::LoopSelfContactUndecided { face, loop, edges, why:
SelfContactUnread }` names why tier 3's simple-loop arm could not decide
whether two edges of one loop meet: `Escalated` (a margin in band;
recourse, the scalar's) or `Unread` (the meeting reader did not finish;
its own recourse). A Python caller reads which one out of the sentence.

## Repair shape

As `TieRefused`'s row says for its rung: add `SelfContactUnread` to the
prelude's validation `pub use`, extend the carried-payloads row, and give
`ValidationError.findings` a word for the reason.
