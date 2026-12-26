---
id: a-curve-face-reader-reads-a-surfaces-stored-axis-over-a-lever-with-no-reach-check
kind: issue
title: curve_face's quadric and torus readers read a surface's stored axis over the carrier's lever with no reach check
status: open
opened: 2026-12-13
priority: P2
cost: M
---


Found by `conic/poly-torus` (PR 9167) in its fix pass, sweeping for the class the orchestrator's ruling on its far-wall row named. `curve_face::pose::within_reach` (`crates/geom-brep/src/curve_face/pose.rs`, beside `within`) now refuses the within-band reader past `STORED_FRAME_REACH` (the session box, until ONEROUND's `a-conic-walks-tangent-pose-reaches-to-the-rounding-reach-handed-down-from-a-tol` hands the run's reach down). Past that reach, the surface's stored frame rotates by its own rounding (its polar factor, `~1e-16` rad), which moves the surface by more than the band at the lever. These curve_face readers read the same stored axis over the carrier's lever from the surface's stored point, and none checks the reach:

- `crates/geom-brep/src/implicit.rs:649` `quadric_form` (a wall's `⊥` across its stored axis, through `geom::Position::squared_distance`), read by `conic_cylinder_form` (`:671`);
- `crates/geom-brep/src/implicit.rs:707` `conic_cone_form` (the cone's axis split);
- `crates/geom-brep/src/implicit.rs:1019` `conic_torus_form` and `conic_torus_jet` (the height along the torus axis);
- their doors: `crates/geom-brep/src/curve_face/conic_quadric.rs:450` `quadric_ladder`, `:515` `cone_form`; `crates/geom-brep/src/curve_face/pose.rs:2020` `quadric_harmonics` (the zero lane); `crates/geom-brep/src/curve_face/circle_torus.rs:398` `circle_walk`; `crates/geom-brep/src/curve_face/ellipse_torus.rs:122` `torus_walk_metered`;
- `crates/topo/src/one_record.rs:523`, which calls `T::within_band(Reader::EdgeOperand, …)` directly and so reads the stored frame at any lever without the pose's reach door. Not a regression: main had no door anywhere.

The forms take the stored directions as exact (`squared_distance`'s own docs), so the axis's rotation is charged nowhere. At a lever past the reach their noise meters may still pass and their answers read the frame's rounding. A sphere's closed-form readers (`conic_sphere_form`, the circle arm's `sphere_first`) read its centre only, a point and not a direction, so they are not in the class. The within-band reader's stage 2 is: `pcurve_cache::limb2_twin` (`crates/geom-brep/src/pcurve_cache.rs:7559`) squares the stored axis and charts every framed surface, a sphere included, through it. So the reach door (`within_reach`) refuses a sphere past the reach too. Not measured: whether a pose with the lever past the reach answers wrongly through any of them. `topo`'s billion-metre slit row reaches the within-band reader only because the noise meter refuses first. The fix is one reach check at the door, or the stored axis's rounding charged at the lever.
