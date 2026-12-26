---
id: a-tool-of-two-wedges-through-a-holes-side-panics-where-a-null-edge-is-walked
kind: issue
title: A ball with a hole flush with a wedge's side panics against a tool of two wedges: site_walks meets a null edge
status: closed
opened: 2026-12-26
closed: 2026-12-26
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

With the first wedge alone, unmirrored, all six ops build. It is the second
wedge that brings the panic: the review of PR 11306 found all 34 of its panicking
scenes to have two wedges, and 17 of them neither mirrored nor moved.

16 results of the 80 scenes of that set panic so, on four holed balls or more,
and one more of the 120 of `gen5.py any 120 2` (`any11_balld_140_move@-140`).

## The cause

The least scene is a ball, one hole flush with a side of a wedge over both
poles, and a second wedge in the same tool. The mirror is not needed, and one
wedge alone never panics. The hole's chord is minted while the second wedge's
section is still open, held by a null edge on another loop of the face. The walk
leaves that loop out. The reach that a turn at a pole is levered at
(`edge_reach`) read every loop of the face, and asked the null edge for its
curve.

## Done when

The scenes build, or refuse typed.

## Done

A null edge adds no arc to the reach, and an open loop's vertices are not read
for its bound from below (`site_rows`). Row: `sweep`'s
`a_hole_flush_with_one_of_two_wedges_is_cut`.
