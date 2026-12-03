---
id: a-cell-a-shared-curve-passes-beyond-its-corner-meets-no-run-in-its-columns
kind: issue
title: a cell the shared curve passes beyond a corner of, missing its columns on both axes, meets no run there, so graph_read refuses at its choice of run on both faces at every depth
status: dispatched
opened: 2026-12-03
priority: P1
cost: M
refs: [a-cell-whose-side-lies-a-rounding-off-a-curved-edge-reads-local-at-every-depth]
branch: embedcorner/past-corner
---


## Finding

Found by EMBEDCORNER's lane `embedcorner/shared-walls` (2026-12-03),
tracing the witnesses of
`two-shared-walls-converging-are-presented-on-one-and-never-parted`
through the census door (harness `embedcorner/shared-walls-measure`,
which names `graph_read`'s refusing step in the departure note).

`band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end_builds_in_every_op`:
4 of its 6 refusals are the plane `7v5` against the cylinder `10v1`
across the ellipse arc `15v1` (span `[0, 0.2014]`), split to depth 40
with both faces `Unpresented::Local`. Each cell holds that arc alone and
no vertex (the plane's `u (1.48541, 1.48695) × v (0.47070, 0.47266)`,
the cylinder's `u (0.77313, π/4) × v (−0.91128, −0.91016)`), the
pair's one near edge, and on both faces `graph_read` refuses at its
choice of run on both column axes: `runs` finds no lift of the arc
whose column coordinate meets the cell's columns, so there is no run
to choose. The kept runs are `2.67` and `1.71`, so this is not the run
lever.

The drum-rounding unit
(`a-cell-whose-side-lies-a-rounding-off-a-curved-edge-reads-local-at-every-depth`,
PR 8032) reads the run nearest the cell on the other axis where none
meets the cell, growing `R` across the columns. Where the curve also
misses the columns, as it does past a corner of the cell, on both
axes, there is no such run on either axis, and every smaller cell
there is the same.

The cylinder's side is EMBEDCHART's ground (a curved face's chart),
the plane's this program's; the reading is `present_curved`'s, shared.

## What a fix needs

A reading of a cell the shared curve passes beyond a corner of, by an
amount the band decides, as a cell the curve does not bound (the face's
part of it all on one side, or none of it), as drum-rounding's is for
a curve beside one side.
