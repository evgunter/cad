---
id: a-foots-search-tries-every-width-where-no-bound-holds-its-slopes-sign
kind: issue
title: A foot's search still tries every width where no bound holds its residual's slope to one sign, and at a held end with no root beside it
status: open
opened: 2027-01-02
priority: P3
cost: M
---

**The gap.** `proved` (`crates/geom/src/curves/one_foot.rs`) starts at the width that the residual's
slope asks for only where `one_root` proves that slope one sign across the bracket. Elsewhere it
tries up to 48 widths from one unit up, and over a box each failing try climbs the symbolic ladder.

- **Splines and spirics have no bound on their third derivative** (`carrier_speed::jerk_hi` answers
  infinity). The bound that is left holds only for a point nearer than the least radius of curvature
  over the bracket, so a point farther off than that tries every width. In the review's population for
  PR 11952, a generic point near a spline took 218,281 carrier reads for 244,742 before; one near a
  line took 66,838 for 226,847.
- **About a centre of curvature** the slope has no one sign to prove. Every width is owed there.
- **A held end whose sign is decided, with no root beside it inside the hold.** In the one looked at,
  in `geom-brep`, the plain intervals decided every try.

No sketch or body was timed where the first of these costs: the ellipse arcs that the drive was slow
on are conics, which have the bound.

**Done when** a spline's third derivative has a bound that `jerk_hi` reads, or a drive over a box of
a sketch with a spline arc is timed and the time is not here.
