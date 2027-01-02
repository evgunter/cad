---
id: a-plane-cylinder-pairs-closed-conic-is-anchored-at-its-regions-foot
kind: issue
title: A plane and a cylinder of either kind are read over the operation's region: the tilted conic is anchored at the region's foot on the wall's axis, so the pair's own region moves where the closed curve starts and a plate with two crossing bosses refuses a pierce
status: review
opened: 2026-12-28
priority: P2
cost: M
pr: 12113
branch: sectcone/plane-cylinder-own-region
---


Filed by the every-pair-own-region unit (`sectcone/every-pair-own-region`), which reads every other pair traced in ℝ³ but the cone pairs over the region its own faces can share (C3).

## What

Handed its own region (the cover, read by its window along the wall's axis, or only the cover's ball), plane × cylinder builds the same section, but its tilted ellipse starts elsewhere. `crates/geom-brep/src/intersect/tilted_section.rs` `TiltedSection::level_with` anchors the closed conic, its parameter's origin and its held arc's phase, at the plane's level at the reach's foot on the wall's axis (`reach.foot_on`), and `crates/geom-brep/src/elliptic_wall.rs` does the same through `held_level`. A narrower region has another foot. Measured on `sweep` `two_curved_rims_tangent_at_a_vertex_alone::two_bosses_crossing_from_a_common_vertex_are_not_embedded`, where the plate's top plane cuts a leaning boss's wall: over the operation's region the ellipse's frame origin is `(−0.5837, 0.1098, 0)` and its held arc `(−0.515, 0.857)`; over the pair's own region `(−0.5762, −0.1152, 0)` and `(0.202, 0.979)`, the same curve. The plate's union then refuses at a pierce, `CurvedPierceUnsupported { operand: B, .. }`, where over the operation's region it builds. A second row reads the region's lever: `section_end_poses::a_section_end_at_the_band_edge_refuses_as_the_inputs_at_the_boolean_and_its_lever_builds` pins `PlaneCylinderParallel`'s margin read across the operation's region (`2.03·t`, `WALL_FIRST`); across the pair's own region it is `1.118·t`, still in band.

So plane × cylinder of either kind (`geom_brep::reads_its_own_region`) stays on the operation's region. The arm itself already takes a `Reach` (`PlaneCylinderPose::decide`, `PlaneEllipticPose::decide`), so handing it the cover is one line in `reads_its_own_region`.

## Done when

Plane × cylinder of either kind is read over its own region, the closed conic's start does not move a build to a refusal (the anchor read from something the region does not move, or the pierce that refused reading a closed conic wherever it starts), the bosses row builds as on main, and `WALL_FIRST`'s margins are the pair's own region's.


## Built (`sectcone/plane-cylinder-own-region`, PR 12113)

`geom_brep::reads_its_own_region` answers plane × cylinder of either kind. The anchor is left as it is, read at the region's foot; what changed is the Boolean's reading of a closed edge, which no longer turns on where its conic starts (the Done's second branch).

Measured on the bosses row: the second boss's foot rim is a whole turn whose seam touches the first boss's wall face. The face reading read the touch's in-band arc on one side of the seam alone, the side its parameter's copy landed on (`t0` over the operation's region, `t1` over the pair's own). The side after the seam reads off the face at either start, and the side before it did not at either: the boundary pass names the seam's meeting with the face's boundary at the span's start alone, so the stop end had no end's piece in the stretch reading.

- `topo` `stretch_reading::at_both_ends`: on a whole turn a meeting named at one end is listed at the other too, its stretch read from there.
- `topo` `face_reading`: a touch at an end reads its arc's part inside the span on every copy of the turn.
- `geom-brep` `Span::is_whole_turn`: the turn rule, public.

Rows: `bosses_tangent_at_a_vertex_build_wherever_their_rims_start` (new, sweep); the door row renamed `two_cylinders_and_a_plane_and_a_cylinder_are_read_over_their_own_region`; `section_end_poses`'s `WALL_FIRST` re-pinned at `1.118·t`. Mutants `plane-cyl-operation`, `no-twin` and `one-copy`.

### Fix pass (after the review of `5df87eb39d9`)

The review showed a pose that built on main and refuses on the head: a rod of radius 0.3 against a wall face that holds its axis, tilted `±ε` off it, round or elliptic. Its tilt row's lever is now the pair's own (`1.04403·t` round, `1.11110·t` elliptic, the same in every frame), where over the operation's region it was about `0.64·t` unturned and another turned: the band of tilts that escalate moved, and no longer turns on the frame. No existing row went red. The pose is pinned, typed, by `sweep` `a_wall_tilted_in_band_off_a_rods_axis` (which also pins plane × elliptic cylinder's own region), not built: building it would need the tilt row to read an in-band tilt as rulings, a lane decision this unit does not make. A seam-touch row on the face reading (`face_reading_rows::a_whole_turns_seam_touch_is_read_on_both_sides`) parts the one-copy reading; the other readers of a seam touch's arc are filed as `a-touch-arc-past-a-whole-turns-seam-is-read-on-one-side-outside-the-face-reading`.
