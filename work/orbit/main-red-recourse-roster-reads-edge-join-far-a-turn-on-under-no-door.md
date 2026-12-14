---
id: main-red-recourse-roster-reads-edge-join-far-a-turn-on-under-no-door
kind: issue
title: Main red (slow set): topo's recourse_roster finds edge_join_far_a_turn_on decided under no door's prefix
status: closed
opened: 2026-11-25
priority: P1
cost: E
closed: 2026-12-12
---


`topo::all recourse_roster::every_decided_name_has_its_door_and_every_site_is_read` (slow set) fails on main with:

> `edge_join_far_a_turn_on` is decided in the crate's src under no door's prefix

The predicate is decided in `crates/topo/src/boolean/edge_join.rs`, which reached main through ORBIT's merges (`47629acd78` / `2b7a9eaf91`). The roster wants each decided name under a door's prefix, with its site read. Found by HELDRECORDS' belt lane (PR 7731) after merging main, and filed here as ORBIT's ground. Not bisected beyond those merges.

Owed: the name moves under its door's prefix (or the door is registered), and the roster row goes green. A slow-set row red on main is a red nightly, so P1. (filed by the HELDRECORDS orchestrator)

**What stands behind the first name** (ONEROUND's whole-face-verdicts lane, 2026-11-30, on `oneround/ev-sector-bound` + its diff, which touches none of the files named): with `edge_join_far_a_turn_on` excepted the row fails on `edge_join_far_short_of_a_turn`, decided in the same file under no door's prefix; with both excepted it fails at `crates/topo/tests/recourse_roster.rs`'s site pass with two findings, "source the reader does not walk: live.rs:2470: neither a `#[path = …]` mount nor an `include!` of a data file" and "a site names the const `GAP`, not declared a carrier: boolean/point_touch.rs: GAP". The row stops at its first assertion, so each is hidden by the one before.

## Closed (2026-12-12, DOCTAIL orchestrator, stale-row sweep)

`topo::all recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`
passes on main's nightly run 48936269506 (main 0ffc16afea, 2026-12-12) (default ε, slow set included). The same nightly
fails geom-core's and geom-brep's own roster rows; those are other
crates' rows, not this one.
