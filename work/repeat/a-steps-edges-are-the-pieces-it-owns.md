---
id: a-steps-edges-are-the-pieces-it-owns
kind: unit
title: A step's edges are the pieces it owns; editor-core and viewer read pieces, radii and spans off the schedule
status: closed
opened: 2026-12-06
priority: P1
cost: M
parent: a-loop-cannot-repeat-inside-a-profile
branch: repeat/a-steps-edges-are-the-pieces-it-owns
closed: 2026-12-06
pr: 8680
---


Unit 4 of the one-namer build (`[ev]` PR 8600; names README N1: "The edges a step drew are the pieces it owns"). Ev leaned to designer A's choice here, which is that rule.

## What changes
- **`profile_edges_of` / `CheckedRecords::spans_of`** (`crates/editor-core/src/program.rs`) answer by owner: a `fillet` step's edges are its run in and arc, and its arrival step no longer answers them. The tests that pin today's timing (`edit_step_segments.rs` ~1161, ~1237) change, with what moved said in the PR.
- **`segment_radii`, `ProfilePieces::publish` and `ProfileProgram::drawn`** read the schedule. `publish` and `drawn` key the member per kernel step, which REPEAT unit 4 (runs) needs.
- **The guided pass's span re-check** (`Decision::StepSpan`, `path/program.rs` ~3355) retires.
- **The viewer's step highlight** follows: CHROME's and VSEAM's ground, announced there. So does `drew_only_its_leg` (`crates/viewer/src/sketch.rs`). It reads the close step's emitted span (`ReplayStructure::steps`) since PR 8642, and that span is what moves to owners here.

Review: **single FULL**.

## Closed

PR 8680. `ReplayStructure::steps` is now each step's owned span, read off `pieces`, and `profile_edges_of` answers by owner: a `fillet` answers its run in and arc, and a fused verb and an `arc_onto` answer what a later step fills. The guided pass's `Decision::StepSpan` check is retired, because the pieces it would re-derive are compared one by one. `publish` and `drawn` take the member per kernel step (`LoopWrittenAt::member_at`). The viewer's `drew_only_its_leg` reads the walk's schedule. The step highlight already read owners. The PR lists which step answers which edges, before and after.
