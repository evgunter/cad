---
id: three-pierce-curvature-pins-read-the-decision-and-not-its-margin
kind: issue
title: Three sweep rows pin a PierceCurvature escalation by its decision alone, so a poisoned (Invalid) charge passes them
status: open
opened: 2026-12-09
priority: P3
cost: E
---



From `green/cone-rim` (PR 8805), the sweep after its review. The
review found that the rim arc's 1e-6 pin, which read
`Escalated { PierceCurvature }` on `bool_pierce_sector_side_curved` by
name, held the red the row was opened for: PR 8579's NaN charge,
`MarginDiag(Invalid)`. PR 8805 pins that row and
`pocket_ring_steep_ellipse::steep_ellipse_poses_build_sound` and
`pinch_faces_tessellate::a_face_through_two_vertices_on_one_point_tessellates`
by margin and band, through `crates/sweep/tests/common/escalation.rs`
`in_band_on`.

These three still match `BooleanDecision::PierceCurvature` with `..`
and read no margin, so an `Invalid` charge passes them:

- `crates/sweep/tests/germ_plane_torus_frame.rs`, the `B3` pose's
  `pierce_in_band` arm (around line 340);
- `crates/sweep/tests/a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta.rs`,
  the `eps() >= 1e-6` arm (around line 126), scoped `>=` where one
  margin is in band at one ε only;
- `crates/sweep/tests/germ_torus_components.rs`, the outcome label
  `"pierce curvature"` (around line 117).

## Done when

Each reads its escalation through `in_band_on` (margin to three
figures and band, measured on a hosted probe at the ε it pins), or
says why the decision alone is the claim.

## The wider class, unread

A second pass for pins that read an escalation by its predicate name
(`diag.predicate`, `.predicate ==`, `predicate: Some("`) hits 71 files
under `crates/sweep/tests` (2026-12-09). They pin predicates other than
the sector side's, and each may hold an `Invalid` margin the same way.
They were not read one by one. Whoever takes this row sizes that class
first: grep it, and keep only the pins that read no margin.
