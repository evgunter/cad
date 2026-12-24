---
id: main-red-topos-recourse-roster-lists-no-line-for-one-side-along-in-region-rs
kind: issue
title: main red: topo's recourse roster lists no line for region.rs's one_side_along, a funnel site named by its caller
status: closed
opened: 2026-12-23
priority: P1
closed: 2026-12-23
cost: C
---


## Finding

Found by EMBEDGATE `pole-joints` (PR 10055), merging main `7f0c81b154`.
`topo`'s `recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`
fails with `an indirect site not listed: region.rs: one_side_along: row`.
`region.rs` is main's own there, and `INDIRECT` in
`crates/topo/tests/recourse_roster.rs` has no line for it. The test is
in the slow set, so the PR gate does not run it unless a diff spells it.

## Owed

The line, with what carries the name (`FORWARDS`, if it takes the row from
its caller), and its `NameCarrier::Call`.

**Closed 2026-12-23 (GREEN orchestrator):** the line `("region.rs: one_side_along: row", FORWARDS)` is in `INDIRECT` on main since `6e0ab4e207`.
