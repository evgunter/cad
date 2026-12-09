---
id: no-test-compares-two-namers
kind: unit
title: The walk-replay agreement test goes; a property test holds names still under fillet insertion and across copies
status: closed
opened: 2026-12-06
priority: P2
cost: E
parent: a-loop-cannot-repeat-inside-a-profile
branch: repeat/no-test-compares-two-namers
closed: 2026-12-07
pr: 8696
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

## Closed

2026-12-07, PR 8696. `chain_shape_random`'s two name comparisons go: a drawn piece in its owner's span, and nothing drawn past the schedule's pieces. With the record read off the schedule, both hold by construction. Every check against geometry, the replay's refusal filing or the program's verbs stays, `window_holds` and its floor included. The PR body lists each check.
- **Added:** `a_fillet_at_a_corner_renames_no_other_steps_piece`. Every leg verb's step has its one `Leg` in the schedule (`to(Start)` draws none: its side is the seam fillet's run in). Rounding a `line_to, line_to` corner to `angle, fillet, angle, to` keeps every other step's pieces named alike and on their carriers. Floor: `legs >= chains`, `held >= chains / 5`.
- A fillet cannot be spliced into a chain as one step, since after it the table takes only binders, so "insertion" is the four-step rewrite of a corner.
- **Carried:** the runs property (N = 1, 2, 3) is a done-when item on `a-chain-repeats-a-run-of-its-steps-with-each`.
- **Flake:** `joint_agrees` compares with geometry and is kept, so `work/profile/chain-shape-random-a-closing-tangent-arc-chain-reads-piece-0-against-its-replay` stays open.
