---
id: the-replay-fills-the-walks-schedule
kind: unit
title: The replay folds over the written steps and fills exactly the pieces the walk scheduled, naming nothing
status: parked
opened: 2026-12-06
priority: P1
cost: H
parent: a-loop-cannot-repeat-inside-a-profile
blocked_on: [the-walk-emits-a-per-step-schedule-of-pieces]
---


Unit 3 of the one-namer build (`[ev]` PR 8600; names README N1).

## What changes
The replay (`Core`, `crates/profile/src/path.rs`, `path/family.rs`, `path/onto.rs`) folds over the written steps. Each verb's lowering is handed exactly the pieces the schedule assigns its step, and returns, for each, a stored segment or "not drawn". It has no free push, so it cannot create, skip, reorder or name a piece.
- **Deleted:** `Core::claim`, `Core::attribute`, and the `current_step()` naming default. `current_step()` stays only for reading a step's values.
- **The pen still carries pending geometry forward.** That flow is legitimate.
- **The seam retrim** is the schedule's own item.
- **"Not drawn"** covers: a far-end `to` at an exact fit, a fused close whose fillet arc fills the side, and a `Zero`-fit run in where nothing trails it. A `Zero`-fit run in IS drawn where the chain's head trails its side's anchor: the previous fillet's run out, `Positive`, on a binder-resolved arrival (PR 8642, `Core::run_in_end`). That run ends at the anchor, and its length is the previous run out's. So "not drawn" for a run in is the pair of fits, not its own fit alone.
- **The replay's recording.** Fused verbs whose rows lower through `fillet` or `arc_fillet` (and the dyn arms that record a step and then overwrite it) record the step they lower only through `Core::rerecord` (PR 8642, `program.rs` `recorded_as`). When the replay's recording becomes the schedule's, that patch goes with it.
- **The lanes** (f64, interval, dual) share the one generic pen and the one schedule.

## Done when
- No emission site names a piece; a grep for `Piece {` in the replay finds only the schedule's.
- Every existing suite is green.
- `pieces`, `steps` and `radii` in `ReplayStructure` are read off the schedule plus a drawn flag per piece.

Review: **dual FULL** (Opus ×2). The largest change in the build.
