---
id: the-walk-and-the-pen-each-refuse-the-order
kind: issue
title: The walk and the replay each refuse a step's order, from two copies of the pen's state
status: parked
opened: 2026-12-06
cost: H
priority: P1
blocked_on: [the-tip-is-five-shapes-and-the-walk-holds-nothing-else]
---


Found in the review of PR 8671 (the replay fills the walk's schedule). There are two refusers of one fact, and two copies of the state they read.

## The walk's order verdict is thrown away
- The replay walks each step as it records it (`Core::record`, `crates/profile/src/path.rs:3408`).
- The walk refuses the step order with the `order` predicates (`crates/profile/src/path/shape.rs:724-725`, `:941-1018`).
- The replay asks the same predicates again from its own state: `path.rs:3477`, `:4962`, `:5038`, `:5324`, `:5653`, `:6500`, `:6511`.
- Where the walk refuses, `record` only parks the fault (`path.rs:3430`). The refusal the user sees is the replay's own, so the walk's verdict reaches nobody unless the replay goes on lowering past it (`Core::agreement`, `PathError::ScheduleDisagrees`).
- `chain_shape_random` holds the two refusers to the same step and class, but nothing makes them one.

## The walk copies the pen's state
- `Walk::bound_arrival` (`shape.rs:465`, set at `:641`, taken at `:524`) is the pen's `Core::bound_run_out` (`path.rs:3285`) without its sign.
- `Walk::drawn()` (`shape.rs:618`) is the pen's `verts.len() >= 2` / `start_ang` reads (`path.rs:3477`, `:6511`).
- `Core::run_in_end` now refuses with `ScheduleDisagrees` where the two disagree on trailing (`path.rs` `run_in_end`). That is a check between copies, not one source.

## What would fix it
The replay takes the walk's verdict as its order refusal, filed at the walk's step with the replay's values for the message, and stops asking the predicates itself. The pen keeps only what the walk cannot know: the run out's sign and the points. Until then, a change to an order predicate's input has to be made in both places.

**2026-12-24, tracker clean-up.** Banded P1, cost H: two implementations of one check.

**2026-12-26.** It waits on `the-tip-is-five-shapes-and-the-walk-holds-nothing-else`, which deletes most of the second copy
(the bound arrival, the run out, the first piece's facts). What is left
then is one refuser for the order.
