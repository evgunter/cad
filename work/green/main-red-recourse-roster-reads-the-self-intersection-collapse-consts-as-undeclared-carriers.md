---
id: main-red-recourse-roster-reads-the-self-intersection-collapse-consts-as-undeclared-carriers
kind: issue
title: main red: recourse_roster reads SELF_INTERSECTION_COLLAPSE_MONOTONE and _SIDE as undeclared carriers
status: closed
opened: 2026-12-21
priority: P1
closed: 2026-12-22
cost: E
---


Seen by BOXFINISH's lane on PR 9693's branch, merged with main at
`3877fc6922`: the slow-set row
`topo::all recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`
(`crates/topo/tests/recourse_roster.rs`) fails with

```
a site names the const `SELF_INTERSECTION_COLLAPSE_MONOTONE`, not declared a carrier: injective.rs: SELF_INTERSECTION_COLLAPSE_MONOTONE
a site names the const `SELF_INTERSECTION_COLLAPSE_SIDE`, not declared a carrier: injective.rs: SELF_INTERSECTION_COLLAPSE_SIDE
```

Both consts came to main with `4eca7f5035` ("embed: certify a spline
wall against itself at its collapsed side"), in
`crates/topo/src/injective.rs`. PR 9693 does not touch that file. Not
yet run on a probe of main alone; the fix is to declare the two carriers
(or list them) as the 12-19 `VERTICES_JOIN` entry in
`work/green/log.md` did.

**Closed 2026-12-22 (GREEN orchestrator):** both consts are declared carriers on main since `4d0dac32b0` (2026-12-21). The row went red again on `OPPOSED_SINK_CORNER` (PR 9722's census door, `6e8c518865`), declared in the same PR that closes this row.
