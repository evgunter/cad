---
id: no-body-reaches-the-booleans-reading-of-a-run-of-short-arcs-at-a-crescents-tip
kind: issue
title: No body the sweeps build reaches the boolean's reading of a run of short arcs at a crescent's tip, so coincident_run is pinned by no row
status: open
opened: 2026-12-23
priority: P3
cost: C
---


`boolean::sectors::coincident_run` (`crates/topo/src/boolean/sectors.rs`)
reads two rims that run along each other over arcs shorter than the band
resolves. Its rows were in
`crates/sweep/tests/a_closed_conic_in_the_partners_face.rs`:
`short_arcs_at_a_crescents_tip`,
`short_arcs_at_a_turned_tip_at_the_finest_band` and
`a_boss_inside_a_hole_sharing_a_vertex_beside_the_tip`. Each built its
operands by extruding rims cut 1e-6 to 1e-4 rad either side of the tip.

An arc that short has its sagitta within ε, so the profile reads it as its
chord and its wall is a plane at half the arc's sweep to the walls beside
it. The walls part by no more than the sagitta (3.75e-12 at 1e-5 rad on
radius 0.3), so the joint is no crease, and its normals are not parallel,
so it is no tangency. The extrude refuses it `SliverJoin`, and the rows now
pin that.

A sketch cannot avoid it. Where two rims of radii 0.3 and 0.1 lie within ε
of each other, `x²·3.33 ≤ ε` at a distance `x` off the tip, each arc's
sagitta over `x` is less than that.

**Owed:** either a row whose rims are cut on one wall (a vertex put on a
rim with no wall edge at it, which leaves the arcs arcs), or, if no
operation leaves such a rim, the removal of the reading.
