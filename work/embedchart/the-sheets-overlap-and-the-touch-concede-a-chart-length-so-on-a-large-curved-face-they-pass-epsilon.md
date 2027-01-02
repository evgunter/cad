---
id: the-sheets-overlap-and-the-touch-concede-a-chart-length-so-on-a-large-curved-face-they-pass-epsilon
kind: issue
title: The touch, the cover, the reach and the sheet's overlap concede a few ulps of the chart at several scales: past K epsilon in metres on a large face, and not one slack for one rounding on a small one
status: open
opened: 2026-12-23
priority: P2
cost: M
---


## What is left (ONEROUND's corner readings, 2026-12-24)

`sheets`' overlap reads the extent's outward bounds with no slack, and the
reach reads an end's own enclosure, conceding what lies inside it only where
that is no wider than `4ε` in metres (`JointEnd`). Both rows of the table
below are gone for those two. The touch (`vacuous`) and the cover (`inward`)
keep `few_ulps`, and `on_canonical_sheet` keeps `chart_slack`; this row stays
for them. `within_touch` and `meets`, named below, no longer exist.

## What is left, and what was measured (EMBEDGATE, 2026-12-28)

PR 9588 as it landed took `few_ulps` out of `vacuous` too: a cell is empty by a
line only where every value of the line lies past it. So **the cover (`inward`)
is the one chart slack left that bounds a face by a line**, and
`the-covers-want-is-taken-few-ulps-in-at-each-end` is the row that removes it;
`on_canonical_sheet` keeps `chart_slack`, and drops nothing, since the cells and
the extent both run out to the rows' own end. "Owed" below is of the strips that
went with the touch, the reach and the overlap.

PR 10210 bounded all of these by a share of the distance past which the walk
clears a pair (`K·ε/4` each, four at one point), and is closed unmerged, as what
it bounded went. What it measured of the slack in metres, on the code before
PR 9588:

- the bound is under the slack from a radius of about 220 at ε = 1e-12 and 2.3e5
  at 1e-9. Below that no answer can depend on it;
- a closed block whose raised part has a tooth dipping through a cylinder patch
  8e-9 m beside a line, at ε = 1e-9: it builds up to a radius of 5e5, and is
  refused there as a `Sliver`, bounded or not. No body was found that the slack
  certified wrongly;
- on faces stated by hand it did: of 83 crossings its review planted, 14 were
  certified with the slack unbounded and none with the bound;
- eight revolved bodies, whole and in a wedge, at radii 1 to 990 and three ε: the
  same verdicts and split counts either way, 240 asks.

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
(both merged below) are on the same slacks' sizes in the chart, not in metres.

The same slacks are read by
`work/oneround/the-touch-reach-and-cover-read-a-corners-two-readings-within-few-ulps.md`
(P1), which asks which reading of a corner's end they should share. If its
answer deletes a slack, that part of this row goes with it, so read it first.

## Merged from `few-ulps-is-taken-at-several-scales-across-injectives-readings` (2026-12-24)

Each reader takes `few_ulps` at another scale: `covered` at each end of
`want`, `vacuous` and the touch at the bare end, the zero-width guard at the
larger of the two ends, `chart_slack` at the larger of the values and a turn.
`continues` admits two arcs of one conic whose widths sum to no more than
`TURN + few_ulps(TURN)`, so arcs that overlap by less than that read as
meeting only at their ends.

**The guard cannot move without the touch** (measured on PR 7086): with the
guard alone on `chart_slack`,
`a_filleted_drum_certifies_across_its_fillet` at `Interval` refused at depth
40. A scale change moves what is dropped, so measure the injectivity rows and
the tour walk before and after. Move them together, or say at each site why
another scale is the one that rounds.

## Merged from `the-touch-rounds-its-own-slack-and-admits-a-cell-past-chart-slack` (2026-12-24)

The touch compares a line against the cell's side less `few_ulps`, a rounded
`f64` add (`present_chart_in`'s clip loop, and `vacuous`), so it admits a gap
up to half an ulp past the slack it states. Reading the gap exactly
(`hi - line.lo() <= few_ulps(hi)`, no rounding for two values that close)
mends it. The body-side effect is gone: `sheets` moves a copy by the same
enclosed turns that a line is placed by
(`a_cell_touching_a_line_misses_the_copy_of_an_extent_ending_on_it`).

## Merged from `the-reach-and-the-cover-grant-few-ulps-at-the-cells-scale-on-a-periodic-axis-where-the-sheet-reads-a-turns` (2026-12-24)

`inward`, `covered` and `meets` grant `few_ulps` at the cell's scale on a
periodic axis. A range stored near `τ`, where `few_ulps` is 1.1e-14, is read
at a cell near `0` with 1.8e-15, while `sheets` reads the turn's scale. No
known body refuses on it now; it stands for an end that is at no corner. A
blanket slack at the turn's scale is not sound
(`work/embedchart/a-clips-edge-end-a-rounding-wide-at-interval-reads-as-reaching-the-cell-past-it.md`,
"Mechanism"). The form that is: per copy, the larger of `few_ulps` at the
stored end and at the cell, carried by `copies_near`, with rows in both
directions.

## Read 2026-12-26 (nothing run)

Is the touch's rounded add (merged above from `the-touch-rounds-its-own-slack-…`)
still there? In one of its two places. The clip loop and `line_on_side` in
`crates/topo/src/injective.rs` now go through `within_touch`, which takes the gap
as `line - at` and compares it with `few_ulps(at)`, the form that section asks
for. `vacuous` still compares `x <= hi + few_ulps(hi)` and
`x >= lo - few_ulps(lo)`, so its slack is still rounded by the add. What is left
of that item is those two lines, which could ask `within_touch` too, keeping
their choice of the line's near or far end by `posed`.
The metres question, and `chart_slack` in `sheets`, read as described above.
