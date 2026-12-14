---
id: the-placement-readings-reach-term-has-no-row-that-reads-it
kind: issue
title: the part reading's placement takes a quarter of the carrier's reach into L, and no row reads it: the mutant 'reach read as infinite' survives
status: open
priority: P3
opened: 2026-12-07
---

**Re-measured 2026-12-14 on `embed/near-run` after its fix pass** (gate profile, ε 1e-9): the mutant that reads the reach as infinite survives every unit row, `each_run_of_a_part_is_placed_on_its_own` included. A reviewer saw it red there at `1c3d2264e3`; since the fix pass that fixture's part is read past the band from the whole carrier before placement runs. The reading below, and the row it owes, stand.


Found by `embed/near-run` (PR 8408), in its mutant run (2026-12-07).

`crates/topo/src/clearance/part_distance.rs`, `by_placement`: the radius
`L` of the balls whose cuts of the carrier make one connected set is the
lesser of the trim's low end and a quarter of the carrier's reach
(`geom::cover::carrier_reach`: a plane's ∞, a sphere's or cylinder's
radius, a ring torus's `min(r, R − r)`). The mutant that reads the reach
as infinite survives every row.

**Which way it errs.** With `L` past the reach a ball's cut of the carrier
can be more than one piece, and one placed station would answer for a
piece it does not lie in: the mutant can clear a part that is not clear.
For a plane, a sphere and a cylinder, though, a ball's cut is connected
at any radius (the distance from the ball's centre to the carrier's
point grows monotonically with the angle about the foot), so there the
term is conservative and no body can tell the mutant. Only a ring torus
can cut in two, and no body or fixture reaching that has been built.

**Owed.** A fixture (the reading's own `Regions` door, as
`part_distance::rows::each_run_of_a_part_is_placed_on_its_own` builds
one) where a ball of radius past a ring torus's reach cuts the tube in
two pieces, one on the face and one off it, read red under the mutant;
or the argument, written at `by_placement`, that the reach term can be
dropped for the plane, sphere and cylinder.
