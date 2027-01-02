---
id: a-boolean-or-split-corner-turns-on-a-splines-fitted-slope
kind: issue
title: The boolean's and the splitter's corner sectors are bounded by a spline edge's fitted slope, which its certificate does not bound
status: closed
opened: 2026-12-24
closed: 2026-12-26
priority: P1
cost: H
branch: splitdoor/corner-directions
---

Found by EMBEDGATE from the code, 2026-12-24, on main `458085c7a7`, while
fixing [the self-touch reading's trust in a fitted slope](../censusread/a-self-touch-whose-edges-leave-off-the-tangent-plane-is-called-a-crossing.md).
**No body has been built that shows it here.**

A spline edge's certificate bounds where the fitted curve runs (within ε of
both faces, its ends on their vertices) and says nothing of its slope. An
extra slope `s` that is gone after a length `h` strays by at most `4/27·s·h`,
so `s = 2.7ε/h` fits inside ε: at a small enough `h`, any slope does. A
direction read off the fit is no evidence.

## What reads the slope

A corner's sector is bounded by the direction each of its edges leaves along,
which is `star::Departure`'s, for a spline edge its fit's slope:

- the shared walk round a vertex (`crates/topo/src/star/walk.rs`, line 271), and
  so the boolean's sectors (`boolean/sectors.rs`) and the splitter's
  (`splitting/neighborhood.rs`);
- the fate cut's side (`boolean/fate.rs` `leaving`, line 457);
- whether a corner is within a half-turn (`boolean/reduce.rs`
  `corner_within_pi`, line 3010).

The spline's bend is refused there; its slope is not. A sector on the wrong
side of a plane keeps or drops the wrong part. The result is validated
afterwards, which stops an invalid body and **not a valid wrong one**.

## What a fix takes

The direction from the two faces the edge is certified on, with its error, as
the self-touch fix reads it; where the faces give none, the typed refusal this
reader already has. A conic, an ellipse, a spiric and a line keep their own.

A row: an operand whose corner's edge is a fit with a slope off its faces, cut
by a plane between the slope and the true direction, its volume against the
closed form.

## A body that shows it (2026-12-29, SPLICE's `splice/torus-halves`)

The torus of radii 2 and 1 about `y`, cut at `x = c` and united again, less its
half past the cut, refuses at 1.37e-12 for `c` 1.5, 2, 2.3 and 2.6:
`SectorPairRead::CutOnRay`, margin 3.3e-12 at 2.3. `sectors::cut_ray` reads a
fitted bound's direction against the line its two faces meet in, and the edge
runs along that line. At 1e-9 and 1e-6 the same operations build. This branch's
`cut_ray` charges the direction's error there; not tried.

## Closed

A departure from a vertex (`star::Departure`) carries the direction that the
edge's two faces say, with its error, and every reader named here takes the
departure. The reading has one home, `star::ground`, which the census shares.
The error is charged to every sign that a corner reads, a Zero too.

**A body shows it, and it is a refusal.** A prism with a corner of 0.7 rad, whose
base edge starts off past its neighbour and is back on its line within ε: the
split and all three Booleans refused it, some as broken invariants of the
kernel's own, and now have the closed form's volumes
(`fitted_corner_rows::a_corner_of_hooked_splines_is_cut_as_the_straight_one`).

**No body was found with the wrong part kept.** The row that this file asked
for, a plane between the slope and the true direction, is refused before any
corner is read: the spline itself leaves on one side of the plane and is on the
other by the end of its hook, so it crosses the plane inside the band, and the
crossing's own reading refuses (`CrossingEscalated`, `SplineCrossingUnsettled`).
Of 1,980 poses probed (nine starts, nine planes, the split, ∩, ∪ and ∖ both ways),
the slope refused 1,325 and the faces 1,025, all of these at the crossing. None
had a wrong volume, on either.

**Left on the slope**: an edge whose faces are of a kind that says no direction,
a spline face's most of all. That is the one home's own gap, and its row is
`censusread/a-wedge-beside-a-spline-face-is-read-by-its-edges-fitted-slope`.
