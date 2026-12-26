---
id: five-more-injectivity-margins-are-levered-at-a-cell-of-the-sweep
kind: issue
title: Five more sites of the injectivity check multiply an angle or a sign by an extent of the engine's own subdivision, as the departure did, in six functions: four by a cell's (the graph's advance, a corner's turn off a curve, the cusp, the monotone arm), two by a piece of an edge's span (the column, a corner's turn off a line)
status: closed
opened: 2026-11-22
closed: 2026-12-24
pr: 8634
priority: P1
cost: H
---



## Finding

From EMBED's lane `embed/remeter` (2026-11-22). Ev's ruling on PR 7095
re-metered the departure reading: an angle is metered at the reach of
the faces it governs, never at a cell of the question's own subdivision
(`docs/DESIGN.md` `[topology.tiers]`). The lane read every funnel
decision in `crates/topo/src/injective.rs` (`decide(`,
`interval_sign_as(`, `is_zero(`, `levered_sign(`; 21 call sites) for
the same shape and re-metered none but the departure. Five sites have
it, in two kinds (corrected after PR 7329's review, which read
`monotone_run` and `leaves_line` at their pieces):

| site | function | what it decides | what it multiplies by | whose extent |
|---|---|---|---|---|
| `self_intersection_graph` | `graph_of` | the shared edge advances along the projection's first axis | the parameter span of the edge's piece in the cell pair (until 2026-12-02; see the note below) | the cell's |
| `self_intersection_corner_departs` | `leaves_graph` | a corner's other edge leaves the curve read through the vertex toward its face side | the parameter span of the curve over the cell's columns, and the rectangle's chart speed | the cell's |
| `self_intersection_cusp` | `cusp` | the two faces' outward normals are opposed (wedge 0 or 2π), decided `Zero` | the cell ball's reach | the cell's |
| `self_intersection_monotone` | `monotone` | the least eigenvalue of `sym(L·J)` is positive | the cell's spans, as `J`'s columns | the cell's |
| `self_intersection_column` | `monotone_run` | a curved edge's chart curve advances one way along a chart axis over each piece | the parameter width of one of the 64 pieces the edge's span is cut into (`PIECES`, `pieces_of`), and the cell's chart speed | a 64th of the edge's span |
| `self_intersection_corner_departs` | `leaves_line` | the other edge leaves the line it meets at the vertex | the width of the piece of that edge's span it is read over, halved by `leaves_line` itself up to 24 times (`LEAVES`), and the chart speed | a piece of the edge's span, under its own halving |

**Note (EMBEDCORNER, `embedcorner/tangent-pair`, 2026-12-02).**
`self_intersection_graph` is no longer a length levered at the piece's
span: `graph_slope` reads the edge's advance along `t` (the own edge
and a run's other edge) for its sign alone under `Band::enclosure_sign`,
and the advance's magnitude is banded through each edge's slope, hulled
into the separator's gradient. The row's other sites stand.

**The four levered at a cell.** A cell thinner than the band cannot
pass `_graph`, `leaves_graph` or `_monotone`, whatever the geometry
does, and a smaller cell makes it worse. The cusp is the reverse: once
the cell's ball is small enough, any two normals read `Zero`.

**The two levered at a piece of an edge.** `monotone_run` and
`leaves_line` do not get worse as the sweep's cells shrink: their
width is a fixed 64th of the edge's span, or `leaves_line`'s own
halving of it. They are still not metered at the reach of what they
govern: a short edge, or a different `PIECES`, moves what they decide,
and the cell's chart speed is the only thing of the cell's in them.
(The count's own doc said it "decides nothing"; corrected by PR 7329.)

**Whether a margin is owed at all**, by Ev's test on PR 7095 ("the
margin is needed for things that must tolerate the geometry being ε
off"):
- `_column` and `_graph` want a sign: that a curve is a graph over an
  axis, or an edge over a direction. `monotone_run`'s own doc says a
  sign of the advance is a sign of it times any positive lever. They
  may owe no margin, only a sign that is not rounding's.
- `_corner_departs` is a corner's turn and `_monotone` a face's own
  turning: angles, which owe a margin at the reach of what they govern
  (the two edges at the corner; the face).
- `_cusp` is tier 3's fact, `WedgeVerdict::End`, which the program page
  already has the cusp site reading off tier 3's verdict.

## Measured

Counters on `embed/remeter-measure` at `a246952d3` (the gate harness
with `embed/remeter` merged in), read with `SD_LOG`: per site, every
read, the reads that did not decide, and of those the reads whose rate
before the cell's factor is strictly signed. "Signed" is an enclosure
that excludes zero, one signed only at rounding size included. For the
monotone arm the rate is the same eigenvalue with each column a unit at
the cell's centre. For the cusp the second column is `Zero` reads and
the third those whose normals' sum is longer than 1e-3. Default ε.

**The tour walk** (85 stops, one process):

| site | reads | undecided | undecided on a signed rate |
|---|---:|---:|---:|
| column | 151,386 | 7,516 | 2,854 |
| corner departs, `leaves_graph` | 158 | 35 | 0 |
| corner departs, `leaves_line` | 10,819 | 4,400 | 925 |
| graph | 79,053 | 8,279 | 2,269 |
| cusp (`Zero`; off-opposed) | 67,045 | 14 | 0 |
| monotone | 94,845 | 70,153 | 18,394 |

**The suites** (`self_intersection_proves_injectivity`,
`shell_cavity_embedded`, `a_seamless_pipe_cut…`, `sf2b_interval_probe`,
`torax_interval`, `clearance::wiring_rows`; 79 tests, 68 processes that
ran a sweep):

| site | reads | undecided | undecided on a signed rate |
|---|---:|---:|---:|
| column | 291,923 | 13,084 | 6,358 |
| corner departs, `leaves_graph` | 286 | 0 | 0 |
| corner departs, `leaves_line` | 49,293 | 5,400 | 3,784 |
| graph | 21,276 | 1,804 | 95 |
| cusp (`Zero`; off-opposed) | 18,597 | 362 | 0 |
| monotone | 5,845 | 3,841 | 2,500 |

**275 census tests through the at-rest gate** (every test of
`measure/gate/census-c2a0c41f40.json` that refused
`Uncertified/Departure/Edge` between plane and plane or plane and
cylinder, in topo, sweep and editor-core, that exists today):

| site | reads | undecided | undecided on a signed rate |
|---|---:|---:|---:|
| column | 12,797,970 | 238,435 | 63,848 |
| corner departs, `leaves_graph` | 66,042 | 25,277 | 528 |
| corner departs, `leaves_line` | 1,451,688 | 745,450 | 275,526 |
| graph | 778,404 | 33,466 | 4,817 |
| cusp (`Zero`; off-opposed) | 821,969 | 29 | 0 |
| monotone | 6,712 | 4,700 | 2,720 |

What the counts do not say: whether a pair refused for one of these
reads. An undecided read splits the cell, and most pairs certify at a
smaller one. The monotone arm's are the largest share on the tour
(18,394 of its 94,845 reads). `leaves_line` is the largest among the
census tests, 275,526 reads on a signed rate, in bodies that refuse at
a shared edge today.

**The cusp read no pair of normals that were not opposed** in any of
the three populations: its `Zero` reads all had a sum shorter than
1e-3. The defect is in its form and unmet here.

## What is needed

Each site read against Ev's test, with the designers where the answer
changes what a margin requires or at what scale:
- the two signs (`_column`, `_graph`): whether a banded sign at a lever
  that is not the cell, or no band;
- the two angles (`_corner_departs`, `_monotone`): the lever each is
  metered at;
- the cusp: read off tier 3's verdict, as the program page has it.

`embed/tangent-corner` met `_corner_departs` from the other side, a
tangent joint's rate straddling zero.

## 2026-11-23: the planar corner's ray is not one of these (embed/corner-pieces)

`ray_inside` (`crates/topo/src/injective.rs`) decides the ray that cuts
a two-line corner at `self_intersection_corner`: the sine of the angle
from an edge to the ray, times that edge's whole length, the far end
less the vertex. The lean it replaces was levered the same way. That
lever is a face's own extent, not a cell's or a piece's of the sweep,
so the decision does not move with the subdivision and is not among
the sites listed here. Whether an edge's length is the lever the ruling
on PR 7095 asks for (how far the narrower face runs from what the
faces share) is not settled by this note.

Ruled after review (2026-11-24): the ray guard is an existing decision
at its site, levered at an edge's own length, and not one of this
row's margins. `SELF_INTERSECTION_CORNER` now meters three quantities
at three scales: the ray's stand-off over an edge's length (a two-line
corner), a strip end's leans over a far end and over the cell's reach,
and a line-and-curve corner's second axis.

**Witness at `leaves_line` (EMBEDCORNER, `embedcorner/short-other-edge`,
2026-12-03).** `band_turn_overrun_fillet_model::the_model_reads_the_box_corner_by_hand_and_every_witness`
(67 E, 4 R at `f64` through the census door, before and after that
lane): plane `2v1` × cylinder `9v1`, depth 40, the plane `Local`. Its
cell holds the line corner at `14v1` (the line `21v1` shared, the circle
`20v1`, about 1e-6 rad long, leaving it) and the circle's far end
`13v1`. That lane now admits the far end, so the cell reaches
`present_plane_corner`, and it refuses at `leaves_line`. The circle's
height above the line grows over its whole span by about 1.3e-8 m, ten
times the band (`zero` 1e-9). Each of the 64 pieces it is cut into rises
about 2e-10, under the band. Halving makes each piece smaller: traced at
depth 17 to 24, the rises are 6.2e-15 to 4.4e-17, all `Def` and positive,
none decided. So the edge is not read at any depth, though its far end
stands more than the band off the line. This is the second kind above
(levered at a piece of the edge's span), and the edge's shortness is
what makes the piece's rise fall under the band.

## Parked on the unit that removes the lever (2026-12-06)

Ev's ruling on PR 8452 takes the lever out of the certificate path:
no length gates a cell's certificate, and tier 3 keeps no run for the
question. This row is re-read at the measure-first of
`no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question`,
which says what of it survives.

## 2026-12-07: the widths are signs (`embed/widths-as-signs`)

Of the table's sites, `self_intersection_corner_departs` (`leaves_graph`
and `leaves_line`), `self_intersection_column` (`monotone_run`) and
`self_intersection_monotone` now read their rates' signs off their
enclosures, multiplied by no length, as `_graph` already did; so do the
corner walk's rise and advance (`leaves_curve`) and the plane corner's
sides (the strip end's two leans and `ray_inside`, which the note of
2026-11-23 (ruled 2026-11-24) kept as a face's own extent). The cap's
base lean is a distance, decided past the band. Left: `_cusp`
(`embed/contact-depth`). The measurement
and what moved are in
`the-widths-of-a-cell-or-a-piece-are-read-as-signs-in-the-certificate`.

## Closed (2026-12-24)

The cusp was the one site left. It reads whether the enclosure of the two
normals' sum holds zero, with no length and no band, and certifies nothing.
Each of the five sites now reads a sign.
