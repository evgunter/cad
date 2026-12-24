---
id: the-part-reading-has-no-stop-for-a-bracket-that-has-stopped-narrowing
kind: issue
title: the part reading has no stop for a bracket that has stopped narrowing: an edge at the band's edge runs its cells to RUN_CUTS
status: closed
opened: 2026-12-17
closed: 2026-12-24
priority: P3
---

Found by both delta-3 reviews of `embed/near-run` (PR 8408): R1's first note, and R2 on fix pass 3's item 13, which judges it the design's cost.

`crates/topo/src/clearance/part_distance.rs:780`, `distance_to_face`'s cell reading. The reading cuts the live pair with the least low until the low is past the band (`Read::Clear`, `:771`), a pair is found within it, or `RUN_CUTS` cuts are made (`Read::Undecided(RunStop::Cuts)`, `:781`). It has no stop for a bracket that has stopped narrowing.

Main's share-nothing bracket has one: `least_distance` reads a bracket whose lower end is in the band and whose refinement stalls as `Least::AtBand` (`crates/topo/src/clearance.rs:4859`, `geom_brep::descent`'s stall). It does not spend its budget.

**Where it shows.** The whole slit ring, slit `K·ε` wide (`crates/topo/src/share_nothing_rows.rs:323`, `a_slit_ring_is_refused_by_the_caps_edge_across_its_slit`). There, the cap's edge across the slit stands exactly at the band's edge, and no cut decides it. Three readings run to `RUN_CUTS`: Interval as built, both scalars turned. Each takes 4.1 to 8.4 s, and the row takes 29.8 s alone (this box, opt 1, ε 1e-9) and 33 to 35 s on the hosted runner. The refusal is truthful, `Budget { RunCuts }`, so this is cost, not soundness. The row is in the slow set for it (`.config/nextest.toml`).

**Owed.** A stall stop in the part reading:
- the low end in the band;
- the high end no longer narrowing over some number of cuts;
- read as a refusal at the band, the way `Least::AtBand` reads it, rather than at the budget.

After that, re-time the row and move it back to the fast set if it fits.

## Closed (2026-12-24, tracker clean-up): fixed

The part reading has the stop: `read_to_face` (`crates/topo/src/clearance/part_distance.rs`) answers `Read::AtBand` when the low end is in the band and `STALL_CUTS` cuts in a row have narrowed nothing. The slit ring row that this row named is what its doc cites. That row is still in the slow set, listed at 18 s in `.config/nextest.toml`.
