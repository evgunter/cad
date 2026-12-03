---
id: a-cell-a-shared-curve-passes-beyond-its-corner-meets-no-run-in-its-columns
kind: issue
title: a conic arc's distance floor read its cover alone, the conic's annulus over the arc's sector, so cells a tenth of a metre from the arc held it near and the pair across it was unpresented at every depth
status: closed
opened: 2026-12-03
priority: P1
cost: M
refs: [a-cell-whose-side-lies-a-rounding-off-a-curved-edge-reads-local-at-every-depth]
pr: 8075
branch: embedcorner/past-corner
closed: 2026-12-03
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

## Trace (embedcorner/past-corner, 2026-12-03)

The curve does not pass beyond a corner of the cell. Measured on
`embedcorner/past-corner-measure` (shared-walls' harness on main), the
arc `15v1` lies, in the plane's chart, at `u ∈ [1.5747, 1.5811]`,
`v ∈ [0.400, 0.420]`, a tenth of a metre from the cell
`u (1.4854, 1.4869) × v (0.4707, 0.4727)`; in the cylinder's, at
`u ∈ [1.369, 1.571]` against the cell's `(0.7731, π/4)`. Sampled in
model space the arc is 0.101 to 0.103 from both cells' stations, whose
balls are 1.3e-3. The two stations are 1e-3 apart, at a point of the
arc's ellipse (the plane's and the cylinder's carriers' meet) away from
the arc.

The arc is held near by `arc_distance_floor`: a conic's floor was its
cover's nearest distance alone, and a conic arc's cover is its angular
sector of the conic's annulus, which holds those points. The floor read
`0` to `6.9e-16` at the plane's station and `3.4e-5` to `5.7e-4` at the
cylinder's. So `Local::of` held the arc in both cells, `Near` paired
them across it, and `cell_region`, which reads the same floor, could
not place either off its face. At any depth the cells near that point
are the same. Presenting the cell whole, with no zero, leaves the pair
unparted: both carriers cross in it.

The reading moved to that floor: a conic's floor reads the arc's pieces
where its cover does not clear, as a spiric's or a spline's does.

