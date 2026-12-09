---
id: the-walk-emits-a-per-step-schedule-of-pieces
kind: unit
title: The value-free walk emits a per-step schedule: each step's pieces, their owners, joints and the seam retrim
status: closed
opened: 2026-12-06
priority: P1
cost: M
parent: a-loop-cannot-repeat-inside-a-profile
branch: repeat/the-walk-emits-a-per-step-schedule-of-pieces
closed: 2026-12-06
pr: 8664
---


Unit 2 of the one-namer build (`[ev]` PR 8600; names README N1, "One namer: the walk's schedule").

## What changes
The value-free walk (`walk_chain`, `crates/profile/src/path/shape.rs`) emits a **schedule**. Per written step it gives:
- the pieces that step fills, each with its owner `(step, role)`;
- the joints it settles (junction checks, the seam);
- for a seam fillet's close, the retrim of the first piece's start.

Each item also names the steps whose values it reads, so a deferred refusal is filed by its recourse (`PathError::deferred`). Covered:
- the deferred fills: a fillet's run in and arc at the resolving step, `arc_onto`'s leg at its director, a fused verb's arrival arc at the binder that lowers it;
- open paths (`path/open.rs`), which `walk_chain` refuses today;
- complete-loop forms.

`ChainShape::pieces` and the step spans are derived from the schedule. The replay is not changed here.

## Done when
- The schedule's pieces equal the replay's record on every chain `chain_shape_random` generates, open chains included. That test is the oracle here for the last time. A value-free schedule lists a fillet's run in whatever the values. The replay leaves it undrawn only when its own fit is `Zero` AND nothing trails its anchor. Where the previous fillet's run out is `Positive` on a binder-resolved arrival, the replay draws the run in at a `Zero` fit too (PR 8642, `Core::run_in_end`). So the comparison's allowance for an undrawn run in reads both fits, not the run in's own.
- The schedule says which step fills each piece, and that agrees with the replay's emission timing today.

Review: **single FULL**.

## Closed

2026-12-06, PR 8664.
- **The schedule** (`crates/profile/src/path/schedule.rs`): per written step, `Scheduled` items. Each is a `Settles` plus the steps it `reads`:
  - `Fill(Piece)`;
  - `Joint { at, continues }`, where the seam is the first piece's joint, settled at the close;
  - `Retrim(first)`, for a seam fillet's close.

  `ChainShape::pieces()`, `continues()` and `spans()` are derived from it.
- **Deferred fills**, landed by `Walk::land`:
  - a fillet's run in and arc, at its resolver;
  - an `arc_onto`'s leg, at its director;
  - a fused verb's three pieces, at the step that lands its arrival.

  The open corner lives in `Opened` / `Walk::resolve*` (`path/shape.rs`), for `[ev]` PR 8631.
- **Open paths**: `profile::path_shape`.
- **Oracle**: `chain_shape_random::filled`, run over the random closed and open chains and the `chain_shape_pieces` corpus.
  - The record leaves out exactly the pieces the fits leave undrawn. The run in's allowance reads both fits.
  - Each drawn piece lies in the replay's span for the step the schedule fills it at.
  - No disagreement found. No fixture reaches a fused verb's `Zero` run out.
