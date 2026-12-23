---
id: the-sheets-overlap-and-the-touch-concede-a-chart-length-so-on-a-large-curved-face-they-pass-epsilon
kind: issue
title: The sheet's overlap, the touch, the cover and the reach drop a strip of a curved face in one cell that only the neighbouring cell reads back, and past K epsilon in metres the neighbour's pair need not be asked
status: closed
opened: 2026-12-23
priority: P2
cost: M
branch: embedgate/chart-slack
pr: 10210
closed: 2026-12-23
---


## Finding

Filed by EMBEDGATE `sphere-concession` (2026-12-23), which holds the
one-chart reading of a sphere to the band and looked at the slack's other
readers. Read off the code; no body was measured, and no wrong
certificate is claimed.

`injective.rs` concedes a few ulps of the chart in these places (its
module docs, "The ε concessions"), and none takes them to metres by the
chart's speed. They are one class: a slack in chart units that knows
neither the metres nor ε.

| concession | slack | which charts |
|---|---|---|
| `sheets`' overlap: a cell overlapping a copy of its face by no more misses it | `chart_slack`, 1.12e-14 rad | each periodic axis: sphere, cylinder, cone, torus, spindle |
| `on_canonical_sheet`: an extent whose rows pass a pole by no more is read as on the sheet | `chart_slack` | a sphere's and a spindle sheet's latitude, by `face_extent` |
| the touch, the cover, the reach (`within_touch`, `covered`, `meets`) | `few_ulps` of the cell's own value, `1.8e-15` or more | each axis of every chart, `v` in metres on a cylinder and a cone |

An angle `a` is `R·a` in metres on a sphere or a cylinder, `ρ·a` at a
cone's radius `ρ`, and up to `(R + r)·a` on a torus. So:

- `chart_slack` passes ε = 1e-12 from a radius of about 90, and is
  1.1e-11 at 1000, the session box's extent;
- `few_ulps` of a length passes it from about 560. **A reviewer of PR
  10076 found this one on a cylinder**: `present`'s clip and its touch
  read a cell 1 to 16 ulps from an edge as holding none of the face,
  which at `v = 1e3` drops up to 1.7e-12 m. It is on main for cells in
  the middle of an edge. (At `v = 1e6` it is 1.75e-9 m, past ε = 1e-9
  too, for a carrier whose origin lies that far outside the box);
- at the default ε = 1e-9 each is a thousand times that: a radius of about
  90,000, a length of about 560,000. **The session box does not rule that
  out.** It bounds the region a face occupies and not its carrier
  (`crates/geom-core/README.md`, "The session box"), so a small patch of a
  carrier that wide, or of one whose origin is that far away, may be inside
  it. No such body was built.

**Each drops a strip of the face in one cell, and the neighbouring cell
reads it back.** A pair of cells is certified as soon as either face
presents `Vacuous`, and `sheets` answers that directly, the touch, the
reach and the cover through `vacuous`, and `on_canonical_sheet` through
`sheets`. Run on an L-shaped face stated by hand on the unit cylinder, at
the default ε, for each but `on_canonical_sheet`: the cell whose side stops
a few ulps inside the face drops the strip, and the cell beyond that side
has its rectangle widened to the line and holds it. So no wrong
certificate of two faces was found. The presentations were run, not the
certificate, and no body.

**Where it can still go wrong** (read off the code): the neighbour helps
only if its pair is asked. The walk measures distance on the cells before
they are widened, and clears a pair past Kε. So the two faces' strips at
one place have to come to less than Kε together: for one strip that is a
radius of about 900 at ε = 1e-12 and 9e5 at 1e-9, ten times the radii
above. And a neighbour with no line in its reach is not widened; whether a
walk can meet that was not shown.

`pole_band` reads the same slack, by `on_sheet` and not by
`on_canonical_sheet`, and is not in this. Of its callers, the one-chart
reading (`meets_on_shared`) decides what it concedes there, the pole
slivers (`sphere_pole_slivers`) name the strip, and `SphereChain::of`
places nothing in it: none drops a point.

## Owed

- Rows that ask the dropping cell and its neighbour together, for each
  reader, against a partner that meets the face inside the strip. Nothing
  pins the widening that this rests on.
- The argument, and its limit, in the module docs.
- A strip dropped only where the two faces' strips together are decided
  less than the distance past which the walk clears a pair, in metres.

`the-reach-and-the-cover-grant-few-ulps-at-the-cells-scale-on-a-periodic-axis-where-the-sheet-reads-a-turns`
and `the-touch-rounds-its-own-slack-and-admits-a-cell-past-chart-slack`
are on the same slacks' sizes in the chart, not in metres.

## Closed

By `embedgate/chart-slack`. A strip is dropped only to a quarter of the
band's escalation in metres, by the chart's greatest speed over the cell
(`Strips`): at one point at most four lie together, one on each axis on
each of the two faces. The argument and its limit are in `injective.rs`'s
module docs ("A dropped strip is the neighbouring cell's."), and each
reader has rows for the pairing, certificate included, and for the limit
(`presentation_rows`).

**No line in the neighbour's reach** does not arise within the limit: an
edge is left out of a cell's reach only where it is decided clear of the
cell's ball by the same escalation, and the strip is narrower.

**A strip that no cell read**, at a reflex corner (found in review): with
cuts a few ulps either side of the corner, the reach let the line go in the
one cell that could hold the strip. A cell is now widened over a strip up
to a line whatever the reach says of the line's edge.

**A cell narrower than a strip** was not widened over the strip, `covered`
read any span that its strips use up as covered, and `sheets` read it as
missing the face anywhere on a periodic axis. Each is closed. One within a
strip of its line still reads empty by the touch, as the argument allows.
The walk stops at `2^-40` of a window's area, so a face a few millimetres
across on a radius past about 1e5 has such cells. None was found on a body.

**Not covered by a row**: an extent that ends on a curve. The neighbour is
presented over the curve's columns (`present_curved`), read off the code.

**On a body** (one bounded try, with the limit in and out): a closed block
whose top is an L-shaped cylinder patch at the chart angle 6.28, and whose
raised part has a tooth dipping 1e-6 through it, 8e-9 beside the notch's
line, at the default ε. No wrong certificate:

- up to `R = 5e5` it builds. At 5e5 tier 3 passes it and the verdict door
  refuses it either way (`Sliver`: the tooth's edge is within the band's
  escalation of the face beside what they share);
- from `R = 7e5` its arcs on the cylinder are not certified within ε
  (`DescriptionUncertified`), short of the 9e5 where one strip passes `Kε`.

Two strips together pass it from about 4.5e5, so this is a reading of one
body and not a proof that none exists.
