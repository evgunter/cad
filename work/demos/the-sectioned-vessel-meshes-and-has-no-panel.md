---
id: the-sectioned-vessel-meshes-and-has-no-panel
kind: issue
title: the tour's sectioned vessel meshes now and has no panel
status: closed
opened: 2026-11-14
priority: P3
cost: E
closed: 2026-12-26
branch: demos/small-scenes
---


Found by `one-chart-table-and-the-lane-takes-every-analytic-chart` (branch `tesslane/chart-table`).

`demos/tour/src/torusvessel.rs` carried wall 1: `tessellate` of the sectioned vessel's hollow (the bellied meridian revolved a quarter turn and shelled), pinned by the trimmed lane's chart-roster refusal, with the instruction "retire this probe and ship the sectioned vessel as this scene's third panel". The trimmed lane now meshes the hollow's spiric-bounded torus wall on the torus chart's row, so the probe is retired and `torusvessel::sectioned` builds the body; `demos/tour/tests/torusvessel.rs::the_sectioned_vessel::the_sectioned_vessel_meshes_to_its_measured_volume` pins that it meshes, passes `check_mesh` and encloses its measured volume within `δ·area`.

What is not done is the panel. A new `TourStop` adds a row to `docs/guide/north-star-audit.md` (its roster is compared with the tour's stops by `crates/pncad/tests/all.rs::the_north_star_audit_has_a_row_for_every_tour_stop`, and its headline counts re-derived), a `demos/README.md` row, and a `[render]` commit for the new cell. The unit that closed the refusal moved no frame and left the scene's panels as they were.

## Closed

It is the stop `torusvesselquarter`, last in the tour (`torusvessel::quarter_stop`): a quarter turn hollowed is a tank for a corner, since the hollow puts a wall behind the two flat sides as well.

In the tour the measured volume had nothing beside it but itself (`crates/sweep/tests/common/torus_walls.rs` holds the same body in the kernel's suite). It is now held to a cavity written a slice at a time: a quarter disc of the moved boundary's radius less a strip along each straight side, which is one area over the foot and one over the neck, and is summed by Simpson's rule over the band (`quarter_cavity`). The closed form lies in the certified enclosure, whose half-width is 5e-8 of the volume, 5e-9 from its middle. All 28 corners are held to their places, and the mesh to the same closed form (`demos/tour/tests/torusvessel.rs`). `TestTorusvessel` builds the body from Python.
