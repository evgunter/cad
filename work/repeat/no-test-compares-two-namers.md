---
id: no-test-compares-two-namers
kind: unit
title: The walk-replay agreement test goes; a property test holds names still under fillet insertion and across copies
status: parked
opened: 2026-12-06
priority: P2
cost: E
parent: a-loop-cannot-repeat-inside-a-profile
blocked_on: [the-replay-fills-the-walks-schedule]
---


Unit 5 of the one-namer build (`[ev]` PR 8600).
- Drop the agreement half of `crates/profile/tests/chain_shape_random.rs`: with one namer, it compares nothing.
- Add a property test over random chains:
  - inserting a fillet renames no other step's pieces, as long as they are still drawn;
  - every step whose verb draws a `Leg` has it;
  - once runs exist, pieces outside the braces name alike at N = 1, 2, 3.

Review: orchestrator's read.
