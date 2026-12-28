---
id: a-pair-decisions-floor-names-itself-where-it-has-no-floor-row
kind: issue
title: ConeDecision::floor and CcDecision::floor answer the decision itself where it has no floor row, so reading it across a swing compiles and names both rows alike
status: open
opened: 2026-12-26
priority: P3
cost: E
---


Found by the review of `oneround/world-differences`.

`ConeDecision::floor` (`crates/geom-brep/src/pair_section/cones.rs`) and
`CcDecision::floor` (`crates/geom-brep/src/pair_section/cylinders.rs`)
map a decision read across a swing to the row that decides its definite
side. Both end in a catch-all that answers the decision itself. So
`read_across` on a decision that has no floor row compiles, and logs both
of its rows under one name. Which decisions may be read across is a
convention, and the two enums hold the same hand-written map.

## What would close it

The decisions read across named by a type of their own, which carries both
rows, so that `read_across` takes nothing else.
