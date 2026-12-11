---
id: a-near-slit-two-line-corner-reads-its-ray-through-the-cancelling-normals
kind: issue
title: A reflex two-line plane corner within a few bands of a slit reads its ray through the sum of its edges' normals, which cancels there
status: open
opened: 2026-12-06
priority: P3
cost: M
---


## Finding

Filed by EMBEDCORNER's lane `embedcorner/acute-corner-quadrant`
(2026-12-06), from its sweep. Stated from the code and one existing row;
no body is measured to need it.

`present_plane`'s two-line corner (`pieces`, `crates/topo/src/injective.rs`)
reads its ray off the edges' own directions (`t1 + t2`) only at a corner
decided convex and acute. Every other corner takes the sum of the edges'
unit toward-face normals, `u1 + u2`. At a reflex corner within a few
bands of a slit (interior angle `2π − θ`, `θ` small) the two normals are
opposed to within `θ`, as at a spike, so the ray's stand-off from each
edge (`ray_inside`, at `SELF_INTERSECTION_CORNER`) is a difference of
two enclosures of 1 that keeps only their roundings. The guard then
refuses the corner `Structural` at its vertex whatever the band.

**Witness.** `injective::presentation_rows::a_spike_or_a_slit_within_the_band_is_not_cut`
at `CAD_TOLERANCE_EPS=1e-12`: a slit five escalation bands wide on a rim
of `1e-2` (`θ = 1e-8` rad) reads `Structural`, where the spike of the
same width is now cut.

**What would read it.** The reading the acute unit's trial used: at a
corner whose edges are decided within a quarter turn of each other and
whose far end is decided off the other's face side, the ray is
`−(t1 + t2)`. The two pieces are then each nearly a half plane, and
`cone`'s oblique solve divides by `sin(θ/2)` of the reflex half-angle,
small here too, so the pieces' coordinates need the same care as the
acute unit gave the convex ones.
