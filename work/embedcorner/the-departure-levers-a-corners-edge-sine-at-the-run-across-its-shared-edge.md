---
id: the-departure-levers-a-corners-edge-sine-at-the-run-across-its-shared-edge
kind: issue
title: The departure levers a cone's edge sine at the pair's least run across a shared edge, so a corner that opens past the band along its own edge is refused
status: open
opened: 2026-12-17
priority: P2
cost: M
design: true
---



## Finding (embedcorner/tongue-needle, 2026-12-17)

A design question, raised and not decided by `embedcorner/tongue-needle`.

Every first-order parting is levered at the pair's extent
(`injective::extent_of`): the least run of either face across the
shared edges the cells are near. A corner of two line edges that is not
acute is read as two cones cut on its ray, the cone on the unshared edge
`e` with its zero at the vertex, so its rate is `e`'s sine off the
separator. That sine is levered at the run across the shared edge, not
along `e`.

On the control tongue (`tongue_rows::rows::the_tongue(5·band, 1e-2,
0.2, 1.5)`) `G`'s edge `Tb–Ga` (0.1 long) leaves `B` at `6e-7` rad and
`G`'s run across `S1–Tb` is `6e-8`: the opening reads `3.6e-14` against
a band of `1e-8`, while moving `Ga` by ε turns that edge by `1e-7` rad,
under the opening. `A`, `F` at `Ga` is the same: `5e-7` rad levered at
`F`'s width across `Ga–Fa`, `2e-3`. Both pairs are valid and robustly
apart; `embedcorner/tongue-needle` refuses them at once
(`EngineRefusal::OpensWithinBand`) instead of splitting to the floor.

Two ways that would read them, neither taken: lever a Point-zero
cone's sine at its own edge's run from the vertex, or read a convex
corner's sector on the shared edge by its rate across that edge (a
plane separator through the edge's line signs a convex sector by its
distance from that line). Either changes what the departure certifies
and moves the tongue's pinned refusals to `Embedded`, so it is a ruling,
with its own soundness argument for the lever it concedes.
