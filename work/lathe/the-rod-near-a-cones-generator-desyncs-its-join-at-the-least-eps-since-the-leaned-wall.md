---
id: the-rod-near-a-cones-generator-desyncs-its-join-at-the-least-eps-since-the-leaned-wall
kind: issue
title: The rod near a cone's generator desyncs its join at the least ε since PR 10976
status: open
opened: 2026-12-30
priority: P2
cost: M
---


`crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs`,
`a_rod_near_the_generator_builds_in_every_order`, passed at the least ε before
**LATHE PR 10976** (merge `97ff94cf10c`) and fails from it. Bisected over main's
first-parent merges between the 12-28 and 12-29 nightlies, in a release build:
the commit just before the merge passes and the merge fails. On main
`6355d31ecc2` (2026-12-29) it fails the same way:

```
the rod at 60°, K first, ∪: a defect: JoinDesync { what: "a marched arc's end names another ray than its tube's last box's sector" }
```

The row's own doc expects its section to escalate a ruling's cut at the least ε.
It now stops on a defect in the join instead, which is not an escalation. It
passes at 1e-6 and 1e-9.

GREEN (lane C, round 16) pinned it at the least ε on `JoinDesync` and those words.

## Done when

The rod builds or escalates as its doc says at the least ε, with no defect in the
join, and the pin comes off.
