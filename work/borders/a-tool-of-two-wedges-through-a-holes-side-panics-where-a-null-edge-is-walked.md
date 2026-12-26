---
id: a-tool-of-two-wedges-through-a-holes-side-panics-where-a-null-edge-is-walked
kind: issue
title: A ball with a hole flush with a wedge's side panics against a tool of two wedges: site_walks meets a null edge
status: open
opened: 2026-12-26
priority: P0
cost: M
---


## What a user meets

A crash, on a cut that has nothing to do with the ball's seam: a ball with one
hole, against a tool of two separate wedges.

> internal error: entered unreachable code: site_walks walks only a loop no
> null edge holds open (held_open): the edge of half-edge 36v7 is null
> scaffolding with no carrier yet, so it has no chart image

(`site_walks`, `crates/topo/src/pcurves/site.rs`.) P0 for being a panic. Two
wedges in one tool are not an everyday shape.

## Measured

`f64`, the default ε, debug assertions on, on PR 11306. Found by its review,
which saw it on main (`fb0b155c24`) too. Azimuths are from the seam.

The scene `cross24_ball_90@23`, of `review-probes/ball-wedge-11306/` on the
branch `doors/lists-keep-their-entries-review` (`gen7.py 80 6`):

- A ball of radius 1, one full revolve, less a sector from azimuth 106 to 113,
  height 0.35 to 0.43, radius 0.3 to 1.6.
- The tool: a wedge from the axis, azimuth 23 to 113, united with a wedge whose
  edge is 0.3 off the axis at azimuth 248, from 238 to 258. Both go past the
  poles.
- Ball and tool both mirrored.

With the first wedge alone, unmirrored, all six ops build. So it takes the
second wedge or the mirror, which was not taken apart.

16 results of the 80 scenes of that set panic so, on four holed balls or more,
and one more of the 120 of `gen5.py any 120 2` (`any11_balld_140_move@-140`).

## Done when

The scenes build, or refuse typed.
