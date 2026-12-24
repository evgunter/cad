---
id: a-routed-pairs-cell-is-presented-against-its-shared-edges-afresh-at-every-pair
kind: issue
title: A routed pair's strip is presented against its faces' shared edges afresh at every cell pair; the ask on its own cells is kept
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

**The ask on its own cells is kept since** (2026-12-23,
`a-cells-presentation-is-read-again-for-every-pair-it-joins`): a cell's
presentation is held for the walk's last level and this one, told by the
cell and what it is near, and a routed pair's near set is the same for
every cell pair of a face pair. What is left is the ask on the strip,
whose pieces are grown to a shared edge and presented afresh each time.
The times above are from before; nobody has taken them again.
