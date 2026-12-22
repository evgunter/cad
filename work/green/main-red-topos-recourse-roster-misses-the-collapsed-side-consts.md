---
id: main-red-topos-recourse-roster-misses-the-collapsed-side-consts
kind: issue
title: Main red (slow set): topo's recourse roster names SELF_INTERSECTION_COLLAPSE_MONOTONE and _SIDE in injective.rs, not declared carriers
status: closed
opened: 2026-12-20
priority: P2
closed: 2026-12-22
cost: E
---


Found by SECTCONE's PR 9603 (slow set, CI run 50671217880 on `5421b1fbf3`, which holds main `48ce8e0285`), which does not touch `injective.rs` or the roster. Red on main `12dd46912b` the same way, on a hosted probe (branch `plane-cone-on-the-value-probe43`, run 50675101423).

## What

`crates/topo/tests/recourse_roster.rs`
`recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`:

    a site names the const `SELF_INTERSECTION_COLLAPSE_MONOTONE`, not declared a carrier: injective.rs: SELF_INTERSECTION_COLLAPSE_MONOTONE
    a site names the const `SELF_INTERSECTION_COLLAPSE_SIDE`, not declared a carrier: injective.rs: SELF_INTERSECTION_COLLAPSE_SIDE

(`48ce8e0285` reports the first alone; `12dd46912b` both.) The consts came with `4eca7f5035` ("embed: certify a spline wall against itself at its collapsed side"), PR 9654, which did not edit the roster; the roster is a slow-set row in a file that PR did not touch, so its gate did not run it.

## Done when

The roster declares both consts as carriers (or the sites read through a door the roster lists) and the row is green on main.

**Closed 2026-12-22 (GREEN orchestrator):** both consts are declared carriers on main since `4d0dac32b0` (2026-12-21). The row went red again on `OPPOSED_SINK_CORNER` (PR 9722's census door, `6e8c518865`), declared in the same PR that closes this row.
