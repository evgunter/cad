---
id: props-and-tier-3-each-derive-a-loops-chart-position-again
kind: issue
title: props' rotational lane and tier 3's side reading each derive a loop's chart position again, beside the lift
status: parked
opened: 2026-11-12
priority: P1
cost: M
blocked_on: [the-walk-window-reads-a-cylinder-faces-side-apart-from-the-rotational-lanes-material-sign]
---


Found by `onedoor/three-walks` (2026-11-12), sweeping for readers that
re-derive a loop's position in its face's chart after `topo::pcurves`'
`Lift` became the one reading of it (DESIGN `[one-way.places]`, "A
loop's position in its face's chart").

Two readings in `geom-brep` walk a face's loop edges on their carriers
and place each on a chart branch by their own rule, with no `Body` and
so without the stored joint elements:

- `geom_brep::props::quad::rotational` (`loop_windings`, `loop_lifts`,
  `edge_branch`): "the chain starts on the first edge's own lift; past
  each edge it gains the edge's branch turns, and past each junction
  the whole turns the closure took off its level gap".
- `geom_brep::chart_singularity::walk_loop` (read by `loop_holds_on_left`
  and `nappe`, tier 3's and STEP import's side reading): the loop's
  winding about the surface axis and the signed area of its chart
  image, from samples of each carrier.

Neither was moved by the unit: both sit below `topo`, take `LoopEdge`s
and not a body, and the second runs at import, before any row is
minted. The question for this slate is whether the rotational lane's
`topo` caller (`props::quad_lane`, which already reads
`pcurves::lifted_images`) can hand the lift's decks down in place of
`loop_lifts`' own count, so the quadrature and the stored lift cannot
place one loop on two branches.

(2026-12-24) Banded P1: two readings of one quantity (`[one-way.places]`), the class that the band names.

## Decided (Ev, PR 11504, 2026-12-26)

The quadrature and the closed forms are handed the lined-up edges and the
side of the face, and work out neither (DESIGN `[one-way.places]`, "code
that holds no lift is handed both"). `loop_lifts`' own count goes, and so
does the side reading in `rotational_material_sign`. A door that runs before
any row is minted, as STEP import's does, reads the same rule from the
chain that it has just placed.

It comes after the one reading that it hands down,
`the-walk-window-reads-a-cylinder-faces-side-apart-from-the-rotational-lanes-material-sign`.
