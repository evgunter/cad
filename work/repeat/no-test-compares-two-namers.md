---
id: no-test-compares-two-namers
kind: unit
title: The walk-replay agreement test goes; a property test holds names still under fillet insertion and across copies
status: dispatched
opened: 2026-12-06
priority: P2
cost: E
parent: a-loop-cannot-repeat-inside-a-profile
branch: repeat/no-test-compares-two-namers
---


Unit 5 of the one-namer build (`[ev]` PR 8600).
- Drop the agreement half of `crates/profile/tests/chain_shape_random.rs`: with one namer, it compares nothing.
- Add a property test over random chains:
  - inserting a fillet renames no other step's pieces, as long as they are still drawn;
  - every step whose verb draws a `Leg` has it;
  - once runs exist, pieces outside the braces name alike at N = 1, 2, 3.
- Keep `window_holds` and its floor (the deferred fillet refusals it held, at least `chains / 20`) when the agreement half goes: it compares the schedule's windows with the replay's filing, not two namers.
  - It holds only a refusal `PathError::deferred` wraps. The ones it leaves unwrapped never reach it: raised at the owner (`step == raised_at`), already stepped, a junction's, or one that moves only the arrival while the fillet resolves. A property test could hold their owners too.

Review: orchestrator's read.
