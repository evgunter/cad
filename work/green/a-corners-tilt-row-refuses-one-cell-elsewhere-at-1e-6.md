---
id: a-corners-tilt-row-refuses-one-cell-elsewhere-at-1e-6
kind: issue
title: A slow-list corner row is red on main at 1e-6, where one intersection refuses at an edge contact before the corner
status: open
opened: 2026-12-24
priority: P2
cost: E
---

## What

`topo::all a_corner_reads_only_its_own_sectors::an_unglued_pair_parallel_at_the_arm_refuses_on_the_arms_tilt`
is on the slow list, which PRs do not run unless they edit the row. At 1e-6
it is red on main `885e51d9429`, with nothing else checked out. The row is
`crates/topo/tests/a_corner_reads_only_its_own_sectors.rs:229`:

```
generic, θ = 100ε, B ∩ A: the edge contact's containment:
Err(Escalated { decision: Crossing(OnEdge), diag: Indeterminate {
  margin: 9.950371902187174e-6, band: { zero: 1e-6, escalate: 9.999999999999999e-6 },
  predicate: Some("geom::CarrierRead::Gap") } })
```

It passes at 1e-9 (not on that main but on a branch merged with main at
`7c3992e1f5c`), and at 1e-12 on the same branch. That branch gives the
output above at 1e-6 to the digit.

## Why

Not traced. The margin is half a percent under the escalation band's top,
so the contact reads in band one step before the corner that the row is
about. The refusal is typed.

## Done when

The row passes at the three ε: its angle is one whose contact is decided at
1e-6, or it names the reading that refuses first there.
