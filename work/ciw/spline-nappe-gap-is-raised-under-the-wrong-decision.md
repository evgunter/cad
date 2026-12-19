---
id: spline-nappe-gap-is-raised-under-the-wrong-decision
kind: issue
title: a spline edge's nappe gap is raised as Crossing(OnEdge) or ConeRoots, never the ArcConeRoots its reading computes
status: open
opened: 2026-12-15
priority: P3
cost: E
refs: [census-a-witness-yields-its-own-decision]
---


Found by the survey for `census-a-witness-yields-its-own-decision`
(2026-12-15). A live instance of the class that unit closes: a site
raising one decision's undecided reading under another's key.

`span_verdict` (`crates/topo/src/boolean/reduce.rs:6176`) computes the
decision a nappe gap belongs to: `ArcConeRoots` for a curved carrier,
`ConeRoots` for a line (`Placed::NappeGap`, `reduce.rs:6238`). Its
spline caller throws that away: `spline_verdict` passes
`&|_, diag| Err(nappe_gap(diag))` (`reduce.rs:5798`), so the decision
the caller's `nappe_gap` closure attaches is the caller's choice:

- `reduce.rs:1647` passes `(&escalated, &escalated)`, raising a spline
  edge's nappe gap as the site's crossing decision (`Crossing(OnEdge)`);
- `reduce.rs:5912` hard-codes `located(BooleanDecision::ConeRoots, diag)`,
  though a spline edge is a curved carrier, whose gap `span_verdict`
  calls `ArcConeRoots`.

The user is told the wrong subject and offered the wrong lever, and the
executed-offer census would re-run the wrong decision.

**What closing it takes.** `spline_verdict`'s nappe-gap argument takes
the decision `span_verdict` passes and raises under it; both callers
stop naming one. If `census-a-witness-yields-its-own-decision` lands
first, the gap carries its own key and this closes with it.
