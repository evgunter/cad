---
id: a-refused-meeting-can-carry-a-false-one-beside-the-run
kind: issue
title: A refused meeting of two spans of one curve can carry a false meeting beside the run, and the census and STEP import read a refusal's meetings
status: open
opened: 2026-12-23
priority: P2
cost: E
---

Found by the review of PR 10117, and the same on main before it.

## What is so

`meet` of two spans of one spline that share a run can refuse, and carry in
`MeetRefusal::beside` a meeting of a pair that has no loop between its
parameters. **Measured** by that review: 85 cases at `f64`. None was seen in an
answer that did not refuse.

A refusal's meetings are documented as decided, so a reader may act on them.

## Who reads them

Read from the code; no body is known to reach either.

- `crates/topo/src/census/curved.rs` `meetings_of` takes a refusal's `found` and
  `beside` as settled points of the two interiors. The run's witnesses come
  first, so a false one is acted on where no witness of the run lies on both
  interiors: `pair_curved_edge_edge` then reports a crossing that is not there,
  in place of the refusal.
- `crates/step-import/src/normalize/singularity.rs` `first_hit` offers them as
  landings of a ray, and reads a refused edge again only as far as the nearest.
  Its rays are meridians, so a pair of one spline is not expected there.

## Owed

A meeting stays in a refusal only where it would stand in the answer.

**Closes when** the review's 85 pairs refuse with no meeting beside the run, and
a row holds one of them.
