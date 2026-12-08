---
id: a-census-meeting-decided-before-a-refusal-still-forwards-the-refusals-escalations
kind: issue
title: A census meeting decided before the walk refused still forwards the refusal's escalations, so a node that built can read as undecided
status: open
opened: 2026-12-08
priority: P2
cost: C
---

Filed by `heldrecords/census-log` (PR 8751's delta review, MINOR-B,
2026-12-08).

## What

`topo/src/census/curved.rs` `interior_meeting` reads two curved edges'
meeting through `meet_unlogged`, which forwards a meeting's escalations
to the node's log wherever `curve_pair::meet` returns `Err`
(`k_stats::unlogged_but_escalations` with `Result::is_err`, ledger row
F49). On `Err(refusal)` whose `refusal.found` already holds a meeting
on both interiors, `interior_meeting` keeps that meeting as decided
(`Some(Some(found))`): the finding stands, or the record confirms, or
∖ reads its coincidence, and no typed refusal is pushed. The
refusal's escalations are forwarded all the same.

So a node whose census decided can carry an escalation on its log, and
`editor_core::drive::classify_replay` reads the first escalation in
decision order as its cue: it bisects a leaf that built, refuses it as
a sliver named by that predicate, or at the depth limit as `Budget`.
The certificate is never wrong for it (the direction is more
refinement, not less), but a leaf can be refused where it decided.

Not measured: no row is known to reach the path. A pair reaches it when
the walk places a meeting on both interiors and then refuses past it.

## Owed

Whether a meeting decided before the refusal supersedes the refusal's
escalations (as `k_stats::splice_superseded` argues for an outcome a
definite reading overruled): if it does, `meet_unlogged` forwards on
`Err` only where `refusal.found` holds no interior meeting, which needs
the predicate to see what `interior_meeting` keeps. A pin that reaches
the path first.
