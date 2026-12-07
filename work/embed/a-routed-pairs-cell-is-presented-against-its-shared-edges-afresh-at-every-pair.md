---
id: a-routed-pairs-cell-is-presented-against-its-shared-edges-afresh-at-every-pair
kind: issue
title: A routed pair's cell is presented against its faces' shared edges afresh at every cell pair, so the drum row runs 1.39× base with or without the strip
status: open
opened: 2026-12-06
priority: P4
cost: M
---



## Finding (embed/wedge-clears review, 2026-12-06)

Between faces that share an edge, a pair of their cells that distance
does not clear is routed to the certificate (`Bound::pair`,
`crates/topo/src/clearance.rs`). It is asked first on the strip, then
on its own cells against `Shared::as_near` (`crates/topo/src/injective.rs`).
Each ask presents both cells afresh against that near set. Gate profile
(dev, opt-level 1), ε 1e-9, on `embed/wedge-clears` against its base:
- `every_drum_of_the_ring_family_holds_in_every_pose`: 24.4 s on the
  base, 34.0 s on the branch (1.39×);
- `a_two_arc_lunes_hollow_holds_turned_six_ways`: 40.5 s on the base,
  44.9 s on the branch.

The branch's times are the same with the strip turned off, so the cost
is the routed certificate, not the strip.

**Untried cut (a reviewer's):** a routed pair's near set is the same
for every cell pair of a face pair, so a cell's presentation against it
could be kept per cell, as `Local` is.
