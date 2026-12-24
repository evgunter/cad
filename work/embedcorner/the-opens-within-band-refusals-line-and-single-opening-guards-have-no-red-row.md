---
id: the-opens-within-band-refusals-line-and-single-opening-guards-have-no-red-row
kind: issue
title: Six guards of the opens-within-band refusal's argument have no row that reddens without them
status: closed
opened: 2026-12-18
closed: 2026-12-23
priority: P3
cost: M
refs: [the-departure-levers-a-corners-edge-sine-at-the-run-across-its-shared-edge, the-control-tongues-needle-face-is-never-presented-beside-its-corners]
---

## Finding (embedcorner/tongue-needle, 2026-12-18)

`injective::opens_within_band` refuses `OpensWithinBand` where no cell
pair under the one asked can part two plane faces at a vertex `V` they
share. Its argument (at its site) rests on guards of which these have no
row that reddens when the guard alone is dropped (measured on the
tongue rows, both hinges included, at both scalars; the band test, the
terms at `W` and the clearing of `W`'s edges each redden a row):

- **The straight corner** (`one_stored_line` on either face's corner at
  `V`). A straight corner is read as a half-plane whose side runs past
  the shared edge (`Zero::Past`), at the rate across the line, which the
  chord between the faces' other edges does not bound. No row has a
  straight two-line corner of one plane beside a convex obtuse corner of
  another at a vertex they share, with the chord within the band.
- **The opening tests**, `Q`'s (convex and obtuse) and `P`'s (reflex or
  obtuse), alone or together. An acute corner is read as one quadrant
  on the shared edge, its sine the in-plane normal's, which the chord
  does not bound. With the terms at `W` dropped too, both together
  redden `tongue_rows::*::a_thin_wedge_whose_hinge_ends_at_an_acute_corner_is_embedded`;
  with them kept the hinge is certified while its cells hold both of the
  hinge's ends, and nothing reaches the tests. A red row needs a pair
  the walk must split at an acute `V` until its cells clear `W`'s edges
  (their reach under a quarter of `|E|`), with the chord within the
  band there. The face's own vertices near `V` cannot force that split
  on a body that passes tier 3: walls standing `phi·y` at turns `t`
  need `phi·y·sin t` past the wedge escalation, while the chord at an
  acute `θ` levered at a run of at least `y` is `phi·sin θ·y`, so the
  walls clear the band only where the chord does too.
- **`V` inside both cells' rectangles**, **every edge a line**, **the
  widening to four reaches** and **`τ`**. Each is what makes the
  argument's step hold (a pair holding `V` at every depth; the
  enumeration of the plane readings; a cleared edge read nowhere below;
  the separator's lean off `E`); none is reached by a fixture the walk
  would certify with it dropped.

## What is owed

A red row for each: a body that is `Embedded` with the guard in place
and refused `OpensWithinBand` without it, at both scalars. For the
straight corner, a plane face whose two edges at `V` are one stored line
(a vertex added on a straight edge) against a thin wedge's obtuse
corner. For the opening tests, a hinge whose cells at an acute `V` must
split below a quarter of the hinge's length for a reason other than the
face's own vertices (another face's feature near `V`, or a curved
neighbour), the chord within the band. For the rest, a pair where the
walk reaches, with the guard dropped, a cell that does not hold `V`, a
face with a curved edge, an edge at `W` cleared of the cell's own ball
but not of a sub-cell's, or a separator leaning off `E` by its reading's
error.

## Closed (2026-12-23, `embed/no-run-gate`, PR 8537)

Moot: the refusal is removed with the lever its argument rested on, so
there is no guard left to hold. The two hinge rows stay, as bodies the
certificate reads `Embedded`.
