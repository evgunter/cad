---
id: two-faces-each-read-by-a-run-past-one-shared-edge-at-its-vertex-are-parted-by-no-separator
kind: issue
title: Two faces each read by a run on past one shared edge at its vertex are parted by no separator: past_read wants a partner whose zero is on the shared cell, so the pair splits to the depth floor
status: open
opened: 2026-12-22
refs: [two-curved-faces-stuck-together-at-a-junction-of-their-section-are-refused-at-the-root-with-no-lens]
---

## Finding

From `embed/stuck-junction-trace` (2026-12-22, main `cf43dad81f`, f64,
ε 1e-9, depth 40, 65,536 pairs). **Seen only in a scratch build** that
lets a sphere and a torus read a run through a straight angle
(`STUCKJ_RUN` and `STUCKJ_RUNREAD` of `probes/stuck-junction/` at
`cd9e99a931`). No body is known to reach it on main, where such a sphere
corner is unread and `Structural`.

The sphere `5v7` and the torus face `10v1` of the spline-edge union
(donut ∪ moved ball, `germ_sphere_torus_placements`), asked alone, refuse
`Uncertified { Edge 28v1, Departure }` at the depth floor after 1,293
splits in 330 s. The last cells close on 13v1 and 14v1, the ends of the
shared section edge `28v1`. There both faces are presented, each by a run
on past the vertex along an edge the other does not share:

- the sphere from `28v1` on along `12v3`, a straight angle of the section;
- the torus from `28v1` on along its own seam line, `5v3` or `7v5`.

`past_read` (`crates/topo/src/injective.rs:20966`) reads a side that runs
past the shared cell only against a partner whose zero is on the shared
cell. Here neither is, and every cell holding the vertex reads both faces
so.

## What a fix needs

A separator for two runs that share one arc and part at its end, or a
presentation of one of the two that stops at the vertex. It is needed
only once a sphere reads the one-shared straight angle (the row in
`refs`, choice A's second half).

## Bodies that reach it (2026-12-23)

With both corner readings in (a torus's coordinate line beside a projected
row, PR 9971, and the one-shared straight run, `embedgate/one-shared-run`),
on main plus PR 9880's diff (f64, ε 1e-9; `embedgate/torus-line-beside-a-row-ab-probe`):

- **The rod in the tube's shadow**
  (`torus_doors_join::a_rod_inside_the_tubes_shadow_builds_at_its_volume`):
  its four cylinder/torus pairs on torus face `6v3` refuse `Uncertified`,
  `Departure`. Traced on `2v5`, `6v3` at edge `30v1`: of its 233 splits, 102
  hold vertex 13v1 with the cylinder run on along `25v1` and the torus along
  its seam `7v5`, both past the vertex. The other three (`4v3` at `19v3`,
  `5v3` at `29v1`, `9v5` at `15v3`) refuse alike and were not traced.
- **The spline-edge union** of the finding above: `5v7`, `10v1` at `28v1`,
  after 1,293 splits, the count the finding gives. The body stops there first.
- **A plane at 45 degrees to the donut's axis**
  (`germ_plane_torus_frame::a_plane_at_45_degrees_to_the_axis_builds_every_op_to_its_volume`),
  first body, plane `6v5` and torus `8v1` at edge `13v1`: of 1,302 splits, 150
  hold vertex 10v1 with the plane running on along `9v3` and the torus along
  its seam `5v3`, and 141 hold 8v1 likewise (`16v1`, `5v3`).
- **The general pose** (`a_general_pose_builds_to_its_volume`), the first four
  bodies: each refusing torus/plane pair splits to the floor with the plane
  and the torus running on along different edges.

The last two were read with two more changes on, each under a switch on the
probe branch: the graph's piece grown to hold a spline side's own parameters,
and a curved side's heading read off its derivative.
