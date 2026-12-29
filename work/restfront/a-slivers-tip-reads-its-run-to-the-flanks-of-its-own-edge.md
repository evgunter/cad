---
id: a-slivers-tip-reads-its-run-to-the-flanks-of-its-own-edge
kind: issue
title: A sliver's tip reads its run to the flanks of its own edge, and refuses
status: open
opened: 2026-12-29
---

A cylinder of radius 1 and height 1, cut by a plane `ψ` off its wall that
touches the wall at the foot
(`crates/sweep/tests/a_rigid_turn_keeps_a_slivers_volume.rs`, `POSES`), leaves
a sliver whose wall and cut meet along one arc of an ellipse, tangent to the
foot at its tip. At the tip the two lean `ψ` apart, over the whole height
above it.

The class and the thickness are read over the shorter face's run, and a face's
run is how far its boundary stands from the edge's whole carrier
(`crates/topo/src/wedge_reach.rs`, module docs). The ellipse's flanks climb
beside the sliver, so its farthest boundary point is only `√(2ψ)` from the
ellipse, and the tip reads `ψ·√(2ψ)`. At `ψ = 3e-6` that is `7.3ε` at the
default ε, in the band, and `split` refuses a sliver that is `3000ε` thick at
its top. At `ψ = 1e-5` it is `45ε`, and builds. Before the class was read over
the shorter run both built.

The run is a lower bound, so nothing unsound passes. A run read straight
across the edge at a station was measured and dropped, for another reason, so
what would serve here is a farther bound at such a tip and not a second
meter.
