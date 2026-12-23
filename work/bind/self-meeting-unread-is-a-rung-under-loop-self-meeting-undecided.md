---
id: self-meeting-unread-is-a-rung-under-loop-self-meeting-undecided
kind: issue
title: pncad: topo::SelfMeetingUnread, LoopSelfMeetingUndecided's why, is a payload rung on no curated list and has no Python word
status: open
opened: 2026-12-22
priority: P4
cost: E
---

(RESTFRONT `restfront/loop-crossing`.)
`scripts/payload-rung-sweep.py --check` names the rung; its
`DISPOSITIONS` row is `argued` non-carriage, and the argument with its
falsifier sits beside the declaration (`topo::SelfMeetingUnread`,
`crates/topo/src/loop_crossing.rs`).

## What

`ValidationError::LoopSelfMeetingUndecided { face, loop, parts, why:
SelfMeetingUnread }` names why tier 3 could not decide whether two parts
of a face's boundary cross: `Escalated` (a margin in band), `Unread` (the
meeting reader did not finish), `Tied` (the two part on one ray, and how
they curve apart was not read) or `Unsided` (no direction is read out of
one of them). Each has its own recourse. A Python caller reads which one
out of the sentence.

## Repair shape

As `TieRefused`'s row says for its rung: add `SelfMeetingUnread` to the
prelude's validation `pub use`, extend the carried-payloads row, and give
`ValidationError.findings` a word for the reason.
