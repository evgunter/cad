---
id: the-departure-levers-a-corners-edge-sine-at-the-run-across-its-shared-edge
kind: issue
title: The departure levers a cone's edge sine at the pair's least run across a shared edge, so a corner that opens past the band along its own edge is refused
status: closed
opened: 2026-12-17
closed: 2026-12-23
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
0.2, 1.5)`) `G`'s edge `Tb–Ga` (0.1 long) leaves `B`'s plane at `6e-7`
rad and `G`'s run across `S1–Tb` is `6e-8`: under `B`'s carrier the
opening reads `3.6e-14` against a band of `1e-8`, while moving `Ga` by ε
turns that edge by `1e-7` rad, under the opening. No separator does
better there at first order: the most any reads is the chord between
`B`'s and `G`'s other edges at `Tb`, `Tb–Te` and `Tb–Ga`, `0.02` (`B` is
reflex there), levered at the same run, `1.2e-9`. `A`, `F` at `Ga` is the
same: the chord between `A`'s `Ga–S1` and `F`'s `Ga–Tb` is `5e-7` (the
one leaves the other's plane at that angle), levered at `F`'s width
across `Ga–Fa`, `2e-3`: `1e-9`. Both pairs are valid and robustly
apart; `embedcorner/tongue-needle` refuses them
(`EngineRefusal::OpensWithinBand`) instead of splitting to the floor:
`B`, `G` at once, `A`, `F` once its cells at `Ga` lie clear of the
faces' edges at `Fa`. At `f64` at the default ε the walk keeps `F`'s
whole length in one cell at `Ga` and spends its pair budget on `A`, `F`
before that: refused `Budget`, as before the refusal was named.

Two ways that would read them, neither taken: lever a Point-zero
cone's sine at its own edge's run from the vertex, or read a convex
corner's sector on the shared edge by its rate across that edge (a
plane separator through the edge's line signs a convex sector by its
distance from that line). Either changes what the departure certifies
and moves the tongue's pinned refusals to `Embedded`, so it is a ruling,
with its own soundness argument for the lever it concedes.

## Closed (2026-12-23, `embed/no-run-gate`, PR 8537)

No run levers a departure any more (Ev on PR 8452, `crates/topo/README.md`,
"The embedding question"), so neither of the two ways above is needed: each
face of a cell pair is read by the side it leaves the separator to. The
control tongue is `Embedded`, whole and pair by pair, at both scalars,
in about 91 splits, in every pose that builds
(`topo` `tongue_rows::*::the_control_tongue_is_embedded` and
`..._in_each_pose_that_builds`). `EngineRefusal::OpensWithinBand` goes
with the lever: step 5 of its argument was the lever, and on this branch
it refused at `Interval` the pair `A`, `F` that `f64` certified.
