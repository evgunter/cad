---
id: winds-once-reads-a-whole-circle-as-an-octagon-and-misses-a-pole-between-the-two
kind: issue
title: "`shell::winds_once` sums a whole circle's azimuth over nine stations, and reads no turn where the chart's axis passes between the arc and the octagon"
<<<<<<< HEAD
status: open
opened: 2026-12-23
priority: P1
cost: E
=======
status: closed
opened: 2026-12-23
priority: P1
cost: E
closed: 2026-12-23
branch: sectarms/winds-once-reads-the-circle
>>>>>>> origin/main
---

Found by the reviewer of PR 10130, 2026-12-23, at ε 1e-6, 1e-9 and 1e-12.

`winds_once` (`crates/topo/src/shell.rs`, 2985 on that PR's head, which
does not touch the file) unwraps the azimuth of an edge over nine
stations. For a whole circle they are an octagon. Where the chart's axis
passes between the arc and a side of it (more than cos 22.5° = 0.924 of
the radius from the centre, near a side's middle) it reads a winding of
about 1e-16, and the truth is 2π. The sign is definite, so nothing
escalates.

**The smallest pose.** A unit ball from `ball_poled`, its pole tilted so
that the axis pierces the plane z = 0.5 at 0.96 of the circle's radius,
at φ = 180°. Cut to z ≥ 0.5, then `shell_open` with thickness 0.01 and
the sphere face open.

**What comes of it.** `wraps_its_period` answers no, and the rim is built
as a ring face with no seam (F3 L4 E2 V2), where the right reading builds
a seamed band (F3 L3 E3 V2). The comment at `shell.rs:2190` says that
such a face should not exist: its domain closes with no wrap edge. No
wrong answer was found: the volume is the closed form's, the body
validates, and its half by x ≥ 0 has half the volume (at 1e-9). At
thickness 0.05 the verb refuses either way.

**The body can't be meshed.** `mesh::tessellate` (ε 1e-9, chordal 1e-4)
refuses `DomainUnread { OuterOpen { winding: Deck { u: 1, v: 0 } } }` on
the sphere's zone at the 8 of 18 directions that are misread. The other
10 mesh closed, with the closed form's area and volume. So a plain verb
on a plain ball returns a body that validates and can't be drawn.

**Not checked:** `band_seam`'s call, cones and cylinders, and an export
of the face without a seam.

## Done when

The turn is read off the circle itself, exactly or enclosed, and not off
its stations, with the pose above as a row.
<<<<<<< HEAD
=======

## Closed

`shell::turn_of` (which was `winds_once`) adds up what each edge turns
about the axis, and an edge's turn is read off its image in the chart
(`shell::edge_turn`), one continuous branch of the azimuth over the edge's
whole interval. No station is read. An edge the image cannot follow
refuses as the finish would refuse its row (`ShellError::NotValid`), and a
turn, a distance from the axis or an image read in band escalates. The
general lane's own reading in band is the exception: it is a lane not
built for the pose (`PcurveCheck::GeneralLane`), so it stays a finding
that ends "not yet".

**The pose.** Over 18 directions at thickness 0.01, the stations misread
none at 0.92 of the radius, 4 at 0.93, and 8 at 0.95 and at 0.96. Now none
is misread, and every body that is built meshes closed with the closed
form's volume. Past 0.974 the pole lies between the two rims, and every
direction measured of this cut refuses typed, before and after. That is
this cut's and not every cut's: with `z ≥ -0.3`, at 1.05 and 1.2 of the
radius, both poles are in the face, and the ringed window that is built
validates and cannot be meshed (`NoShift`), before and after. That is the
limit `crates/sweep/tests/shell_curved_mouth.rs` states in its header.

**A rim through a pole.** The reviewer of the closing PR found that a cap
whose rim passes through the far pole has the same defect: such a rim has
no turn, and was answered as one that comes back. It is now an answer of
its own (`Turn::MeetsAxis`). The chart then wraps where the faces hold a
pole inside them (`holds_a_pole`), as that cap does, or where two of their
boundary's cycles each pass through a pole (`cycles_wrap`). It does not
where poles are only corners of one cycle, as on a ball's wedge. No verb
pose was found with two such cycles, so that arm has a row at the function
alone. With the pole about a micron inside the rim the cap is not meshed,
shelled or not
(`a-cap-whose-pole-is-a-micron-inside-its-rim-chords-the-rim-too-finely-to-wind`).

**What was not checked, checked.**

- `band_seam` (now `sides_turn`) had the defect, and a verb reaches it: a
  bored ball between two planes, its pole near one rim. At `0.2 ≤ z ≤ 0.6`
  the stations refused a zone that now opens to two bands. At
  `-0.5 ≤ z ≤ 0.5` they built a body that cannot be meshed, which now
  refuses typed. Both are rows. A side that passes through a pole refuses
  typed, unless the other comes back. The nesting read beside it still
  stands on stations
  (`a-rims-nesting-unwraps-its-azimuth-over-stations-that-can-miss-the-axis`).
- An ellipse on a cone had the defect in the reader: the axis passes its
  middle at any part of its long radius. It and a spline are read by the
  same image, each with a row. An
  oblique cut through a cone's tip does not reach it: the offset door
  refuses `ApexWindow` first.
- The export of the face without a seam was not checked: these poses no
  longer build one.
>>>>>>> origin/main
