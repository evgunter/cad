---
id: the-boolean-and-the-split-pair-feet-along-a-section-by-two-readings
kind: issue
title: The boolean and the split pair a section's crossings along its carrier by two readings, in other metres and with another wrap
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Both engines put the crossings of a face in order along a carried
component and join each that leaves forward to the next.

- The split: `pair_along` (`crates/topo/src/splitting/wall_runs.rs`) sorts
  all of a face's feet, a gap metred by the carrier's speed halfway, and
  has no wrap: an arc across the seam of a closed component is `Unpaired`.
- The boolean: `foot_travel` (`crates/topo/src/boolean/join.rs`) decides
  one pair's travel, metred at a floor on the speed between the feet
  (`FootSpeed`), and goes round a closed component.

One question wants one home (`[one-way]`). It would stand beside
`chord_join`, which both engines may name (`[topo.homes]`): `Along`,
`Faced` and `FootSpeed` move there from the boolean, the two decision names
stay each engine's own, and the split takes the nearest partner ahead. That
also gives the split its reading of a closed component, which
`splitting::wall_runs` marks *Not yet*.
