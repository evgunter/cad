---
id: a-merge-row-cuts-its-fixture-with-the-splitting-engine
kind: issue
title: A row of the merge's cuts its fixture with the splitting engine, for want of a wedge of a closed spline wall
status: open
opened: 2026-12-26
priority: P4
---


## What

`merge_faces::spline_rows::a_run_that_refuses_is_skipped_without_its_classs_others`
(`crates/topo/src/merge_faces_spline_rows.rs`) needs a solid with one spline
face that does not close a turn, on the record of a wall that does. It gets
it by `crate::split` of a barrel, so a file at the crate's root names the
splitting engine once more than it did (`scripts/gates/engine-leaves.sh`).

## What a fix would be

A fixture beside `barrel_solid` (`crates/topo/src/test_support_closed_wall.rs`)
that builds that part of a barrel with the Euler doors, and the row reading
it. The marker at the call then goes.
