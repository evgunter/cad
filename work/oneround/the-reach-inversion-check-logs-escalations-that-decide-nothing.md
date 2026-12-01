---
id: the-reach-inversion-check-logs-escalations-that-decide-nothing
kind: issue
title: geom-brep: checked_above's undecided reach_inversion readings land in the escalation log though they decide nothing
status: open
opened: 2026-12-01
---


## What

`geom_brep::checked_above` (`crates/geom-brep/src/reach.rs:191`) checks that a
bound from above read off the faces' covers is not short of the bound from
below. It decides `reach_inversion` through `decide_reported`
(`crates/geom-brep/src/reach.rs:196`). A definite Negative drops the bound
from above and is counted; anything else keeps it, an undecided reading
included.

So an undecided reading changes nothing the caller returns, but it is
recorded in the escalation log like any refusal's cause. On the
contact-edge corpus at 1e-9 that is 19 escalations (measured on PR 7262,
head `0b4b328a92`):
- `contact_edge_must_carry`: 7;
- `review_contact_edge_must_carry_r1_probes`: 4;
- `review_contact_edge_must_carry_r2_probes`: 8.

None of the 19 is an inversion.

Two kinds of reader look at that log:
- a refusal's recourse picks a culprit among the escalations;
- the memo-hit asserts compare two runs' logs.

The first may name a check that refused nothing. `k_stats::unlogged`
(`crates/geom-core/src/k_stats.rs:776`) keeps a reading out of the log,
but it needs a ledger row in `docs/predicate-dimension-audit.md` that
argues why.

## Fix shape

Decide whether the backstop's reading belongs in the log. If it does not,
read it through `check_unlogged` under a new ledger row, or as a plain
comparison of the two lengths against the band's width with no sign.

## Done when

An undecided `reach_inversion` reading appears in no escalation log, or
a ledger row argues why it should.
