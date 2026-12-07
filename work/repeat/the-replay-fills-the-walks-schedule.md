---
id: the-replay-fills-the-walks-schedule
kind: unit
title: The replay folds over the written steps and fills exactly the pieces the walk scheduled, naming nothing
status: closed
opened: 2026-12-06
priority: P1
cost: H
parent: a-loop-cannot-repeat-inside-a-profile
branch: repeat/the-replay-fills-the-walks-schedule
closed: 2026-12-06
pr: 8671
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

**From unit 2's review (PR 8664).**
- The walk holds some per-item facts as window state, "since the last fill": `bound_arrival`, `onto_start_drawn` and `head` in `path/shape.rs` `Walk`. When the replay moves onto the schedule, those facts become facts on the item. An example is the run in that trails a binder-resolved arrival, which the oracle now re-derives from the previous fill's step form (`chain_shape_random::binder`).
- The oracle (`chain_shape_random::filled`) checks pieces, drawn-ness and filling steps. Its only check on `window` is that a fill's window runs from its owner through its filler. It should also check the schedule's other outputs against the replay's own record of them: `continues` per joint item, `window` against the steps a deferred refusal is filed across, and `Retrim`.

## Done when
- No emission site names a piece; a grep for `Piece {` in the replay finds only the schedule's.
- Every existing suite is green.
- `pieces`, `steps` and `radii` in `ReplayStructure` are read off the schedule plus a drawn flag per piece.

Review: **dual FULL** (Opus ×2). The largest change in the build.

## Closed

PR 8671. The walk steps one written step at a time (`shape::Walker`), and `Core` walks each step as it records it. Each emission fills the next piece the schedule names for that step (`Core::fill`), or declares it not drawn (`Core::not_drawn`). `claim`, `attribute`, `rerecord` and `record_radius` are deleted. The fused dyn rows record their own step before calling the kernel. `ReplayStructure::{steps, radii, pieces}` are read off the schedule plus a drawn flag per piece (`structure::read_off`), the complete-loop forms' records included. The seam retrim needs the schedule's `Retrim` item. The walk's bound-arrival fact is now `Scheduled::trails`, which the replay's run in and the oracle both read. The oracle also checks `Retrim` and the windows of deferred refusals. No piece name, refusal attribution or golden moved.
