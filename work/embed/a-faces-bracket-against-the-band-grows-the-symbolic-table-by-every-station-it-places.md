---
id: a-faces-bracket-against-the-band-grows-the-symbolic-table-by-every-station-it-places
kind: issue
title: Over a family at Sym<Interval>, the bracket against the band places each witness station at the body's scalar and interns every node, so one pair's distance ask takes gigabytes
status: open
opened: 2026-12-22
priority: P2
cost: M
---

## Finding (2026-12-22, `embed/crossing-search-ends`)

Asked `embedded` at `Sym<Interval>`, a notched plate over a wide family
grows its symbolic session's node table without a bound the ask states.
The body is the notched plate of `injective::crossing_search_rows`
(`notched`, tip `Down`: a `3 × 2` plate built by `prism_ops`, its V's tip
at `(1.5, t)`), over `t ∈ [0.45, 0.55]`, depth 40, ε 1e-9, topo at opt 0:

- 1,024 pairs: 2.0 GB after 28 s, stopped there without a verdict;
- 4,096 pairs under a 4 GB address cap: aborts after 47 s, `memory
  allocation of 679477264 bytes failed`.

The same plate extruded (`sweep::extrude`) refuses at 65,536 pairs in 6 s
and 0.23 GB, so the two bodies' stored planes are read differently here;
why was not looked into.

**Where.** The backtrace of the abort:
- `geom_core::sym::intern` (`crates/geom-core/src/sym.rs`), growing the
  node table;
- `topo::contain::contfp` under `cell_region::place` and
  `cell_region::station_region`;
- `clearance::RegionMemo::station`, from `Bracket::witness`
  (`crates/topo/src/clearance.rs`);
- `clearance::least_distance`, a pair of faces' bracket against the band.

`witness` places a station of each cell at the body's own scalar wherever
the cell's region is undecided. Each placement evaluates the point and
walks the face's rays at `Sym`, and every node it mints stays in the
session. The memo keeps a station from being placed twice, and nothing
bounds how many the bracket places.

**What this row asks.** A bracket whose placements cost a bounded number
of nodes: for example a trial scope around each placement
(`geom_core::k_stats::trial` drops a scope's mints), if the answer read
from it is a plain verdict.

**The ask's decision log has the same shape** (PR 9857's review). The
crossing proof's search is bounded for one path, and an ask's log is
that bound times its pairs. Each pair is read each way round (`passes`,
twice), and each reading logs up to nine stations and 1,024 pieces for
each end of its interval (`injective::END_READINGS`). At 65,536 pairs
that is `65,536 × 2 × (9 + 2·1,024) = 2.7e8` entries. It is a ceiling: the
most one search has been seen to read is 157, and the parameters it reads
beside its pieces are not logged.
