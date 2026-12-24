---
id: the-placement-readings-reach-term-has-no-row-that-reads-it
kind: issue
title: the part reading's placement takes a quarter of the carrier's reach into L, and no row reads it: the mutant 'reach read as infinite' survives
status: closed
priority: P3
opened: 2026-12-07
closed: 2026-12-24
---

**2026-12-23, `embed/rest-feet-run`:** `by_placement` is gone. The same
term is now `cell_region::one_disc_radius`, read by `cuts_in_one_piece` for
every set the feet run clears (`part_distance::by_feet`). The mutant that
takes every carrier as cut in one piece is red on the cone alone
(`feet_rows::parts_beside_a_cone_and_across_a_pole_are_placed`, a line
between the two nappes, cleared wrongly). On a ring torus it still survives,
the two-unit trim below included, for the run now cuts a piece until its
own set clears. The torus fixture is still owed, or the argument that none
exists: a line from one wall of the tube to the other has a middle as far
from the carrier as the tube's radius, and a trim that parts the two walls
runs no farther than that from the line.

**Re-measured 2026-12-14 on `embed/near-run` after its fix pass** (gate profile, ε 1e-9): the mutant that reads the reach as infinite survives every unit row, `each_run_of_a_part_is_placed_on_its_own` included. That row calls `by_placement` directly (no floor is read before it), with the trim half a unit off: a quarter of the torus's reach (0.075) and the trim's 0.5 both keep the line's two runs apart, so the mutant's `L` of 0.5 reads them as the row expects. The red a reviewer saw there at `1c3d2264e3` came from elsewhere: `past_the_band(∞)` read false then, and the mutant's infinite quarter-reach returned `None` before placement ran.

**2026-12-15, the row it owes (fix pass 2):** the same row now reads the trim two units off as well, where the mutant's ball holds the whole line as one run, placed once at its start off the face.


Found by `embed/near-run` (PR 8408), in its mutant run (2026-12-07).

`crates/topo/src/clearance/part_distance.rs`, `by_placement`: the radius
`L` of the balls whose cuts of the carrier make one connected set is the
lesser of the trim's low end and a quarter of the carrier's reach
(`part_distance::carrier_reach`, read off
`carrier_distance::reach`: a plane's ∞, a sphere's or cylinder's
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

## Closed (2026-12-24, tracker clean-up): merged into `the-reach-check-on-a-set-about-a-piece-guards-no-carrier-it-reads`

This row asked for a torus fixture that reads the reach term, or the argument that none exists. That row gives the argument, for a plane, a cylinder, a sphere and a ring torus, and asks for the term to go.
