---
id: a-rod-less-a-cross-pin-panics-in-debug-where-a-ring-path-search-leaves-a-box-reading
kind: issue
title: A rod less a round pin across it panics in a debug build: an agreeing ladder's debug assertion meets a ring path that searches over boxes of its own
status: open
opened: 2026-12-25
priority: P0
cost: E
---

Found by BOXFINISH's lane on an edge's end at a parting rim, on main at
6c9c520db83 (`f64`, a build with debug assertions). The same four poses
built at 9604c3f0a56, before PR 11053.

**The pose**: a rod of radius 1 less a round pin of radius 0.3 across it,
both turned bodies, by `topo::subtract`.

**What happens**: `Held::agreed` (`crates/geom-core/src/ladder.rs`) panics
with "a point ladder's rung left a reading over a box (climb_agreeing says
what T owes)". The way there is `boolean_op` → `through_the_join` →
`bool_connect` → `RoleLane::resolve` → `ring_run_turn` →
`path_island_winding_closed_by` → `IslandReading::read_paths_from` →
`climb_agreeing::<f64>`.

**The false premise**: `climb_agreeing`'s doc says that a reader that
decides over boxes of its own in a point run would meet the assertion, and
that no agreeing ladder reads one today. A ring's paths across a round wall
do. By reading, the ladder's rule for a point is still right there: a point
has no other members, so a reading that a search left open over a box of its
own is no member's, and `Run::passed` answers past it. Then the assertion is
what is wrong, and not the body.

**Not known yet**: which reading it is, and what a build without debug
assertions answers. P0 until that is known, since a rod with a hole across it
is everyday geometry. If such a build answers as before PR 11053, this is P1.

**Sweep with it**: the other callers of `climb_agreeing` whose rungs may
search over boxes in a point run.

**Done** when the four poses build at `f64` with debug assertions on, a row in
the fast set holds one of them, and the doc names what reads so.
