---
id: a-cylinder-cell-sags-past-a-gap-of-a-few-band-widths-at-the-depth-floor-where-its-radius-reads-the-gap
kind: issue
title: A cylinder cell sags past a gap of a few band widths at the depth floor, where its radius about the axis reads the gap at any depth
status: closed
opened: 2026-12-10
priority: P1
cost: M
pr: 8948
branch: embedwalk/radial-depth
closed: 2026-12-11
---


## Finding

`reach_wall_chord_rows::a_vertex_on_a_curved_face_is_confirmed_by_its_trim`
(`sweep`) refuses `Budget(Depth)` at the gate's budgets at the drum's
wall, Cylinder `3v1` (`R = 1`), against the face Plane `6v1` of a cube
whose corner stands `δ = 20ε` inside the wall: true gap `2.000e-8`,
refined from the faces' points. Measured on
`curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented`'s
`## Traced (2026-12-10, …)` (probe runs 48694107385 and 48695805320,
`embedwalk/curved-witness-trace-probe`, MEASUREMENT ONLY).

At the floor the wall's cell spans `du = 1.53e-3`, and along its normal
it sags `2.94e-7` (`R·du²/8`), fifteen times the gap. Its hull is its
carrier to `1e-15`, and the cube face's part is exact. No direction
parts the two hulls: the faces' nearest points read `−5.1e-7` and the
five read `−2.40e-7` at best. Recentred on the nearest points:

| rescale of the floor pair | `2^2` | `2^0` | `2^-2` | `2^-4` | `2^-6` … `2^-10` |
|---|---|---|---|---|---|
| best support gap | `−4.7e-6` | `−2.7e-7` | `+1.6e-9` | `+1.9e-8` | `+2.0e-8` |

So the walk would see the gap once the cell's `u` comes under
`√(8δ/R) = 4e-4`, two to four levels past depth 40. The face-level depth
gap read at the root (`parted_in_depth`,
`crates/topo/src/clearance.rs:5377`) refuses the same `20ε`: its two
pads, `2 × boxes::sweep_pad_width` (escalation `10ε` and `2ε`, twice),
come to `24ε`.

## The smallest fix (EMBEDWALK)

Read the depth about a cylinder cell's axis per cell pair on the
distance path. The cell lies at its radius exactly, and a partner's
plane part lies within the radius of its farthest corner, since
distance from a line is convex. So `R − max_corner_radius` (or
`min_radius − R` for a partner outside) bounds the pair's separation
from below with no sag in it. The probe reads `+2.000e-8` at the floor
and at every rescale from `2^4` down. A partner outside the radius
needs its least radius, which is not at a corner (on
`review_curved`'s floor pair, `+7.8e-8` from the face's points). The
same holds for a cone's or a sphere's cell about its axis or centre.
Whether the cell-level reading owes the face-level pads is the design
question: it reads carriers the walk already holds as enclosures, not
a placement.

## Measured: a torus's and a sphere's cells (2026-12-11, the umbrella's second residue trace)

From `budget-refusals-on-valid-bodies-at-the-merged-gate`'s
`## Traced (2026-12-11, …)` (`embedwalk/umbrella-trace-2-probe`, MEASUREMENT ONLY: the gate's ask logged and passed on main `7a8a776386`, each refused pair traced, each departure split's presentation states named; hosted `probe.yml` runs 48704418242 and 48707744177, slow set, default ε). Two more shapes, each two faces that
share nothing and stand parallel a band or a few apart. The curved
cells sag past the gap long before the walk's budget lets them shrink,
and the distance from the carrier's centre curve or centre reads the
gap at every depth:

| test (`sweep`) | refusing pair | gap | the walk at the budget |
|---|---|---|---|
| `verbs_tubewall_r2_probes::r2_the_thinnest_accepted_wall_still_validates` | Torus `1v5` / Torus `4v1`, the tube's outer and inner halves (one ask) | `1.02e-8`: the wall, the two tori coaxial | `Budget(Pairs)` at depth 21. Cells `0.29` and `0.19` m across; the best of the five directions is `+9.4e-9`, inside the band |
| `verbs_tubewall_r2_probes::r2_the_wall_has_a_nonempty_escalating_zone` | `1v5` / `4v1` and `2v3` / `3v1` (7 asks) | `1.0e-8` to `3.1e-8`, the walls the ladder builds | `Budget(Pairs)` at depth 21 or 22, cells `0.12` to `0.29` m; the five read `−2.4e-3` to `+4e-12` |
| `offer_rows::nested_off_axis_in_band_subtract`, `offer_rows::nested_off_axis_in_the_zero_band_subtract` (children of `every_sphere_offer_passes_just_below_it`) | Sphere `1v3` (radius 1.3) / Sphere `2v1` (the cavity, radius 0.4, its centre `0.9 − D` off), one ask each | `D = 5.5e-9` and `Z = 5e-10` by construction, raised at the offer's tolerance | `Budget(Depth)`, cells `5.8e-3` and `4.7e-3` across, normals 0.18° apart; the five read `−1.4e-7` |

On the tube walls 22,335 to 29,476 splits of a refusing ask go to each
pair at the distance arm (lower bound at or below zero, or in the band),
and no other arm is reached: the pair shares nothing. The sphere-centre
reading is the one the `## The smallest fix` section names for a sphere.
The torus's is the distance from its core circle. A point of either
tube lies at its minor radius from that circle exactly, so the walls'
gap is the difference of the two minor radii.

## Fixed (2026-12-11, PR 8948)

`topo::clearance`'s distance path reads a cell pair's depths about a
curved carrier's locus where the box margin, the supports and the parts
leave it open (`parted_about_loci`, site `clearance_radial_gap`). The
loci are a cylinder's axis, a sphere's centre, and a torus's or a
spindle sheet's core circle. Each cell's hull is read as a cover
(`Cover::range_about`), and a curved cell's hull is met with its
carrier at its level (`Surface::level_over`, a new reading in `geom`'s cover module). A point set's least
distance from a line or a point is read along the direction to its
nearest point (`least_off`), not off its ball. That is the partner
outside the radius, whose least radius is not at a corner. A cone is
left out because it lies at no level about its axis
(`coaxial-cone-walls-a-thin-gap-apart-have-no-depth-that-parts-them`).

The reading takes no pad. Its cells are carriers lifted into the
question's frame, so it reads no vertex and no placement. A plane
face's part carries the same ε concessions that the support arm's
reading of it already carries, unpadded.

The witnesses, asked `clearance::embedded` at the gate's budgets by new
`sweep` rows, are red on main `9007f10902` (probe run 48718533556) and
green on the PR (48719410786):

| row (`sweep`) | main | PR |
|---|---|---|
| `reach_wall_chord_rows::a_cube_corner_twenty_eps_inside_the_drum_wall_is_embedded_at_the_gate` (`δ = 20ε`) | `Budget(Depth)` Cylinder `3v1` / Plane `6v1` | `Embedded`, 0.06 s |
| `verbs_tubewall_r2_probes::r2_the_thinnest_accepted_walls_are_embedded_at_the_gate` (first build `1.02e-8`, ×2, ×4) | `Budget(Pairs)` Torus `1v5` / `4v1`, 9.6 s | `Embedded`, 0.67 s |
| `snowman::a_ball_less_a_nested_ball_two_band_widths_in_is_embedded_at_the_gate` (`gap = 2·escalate`) | `Budget(Depth)` Sphere `1v3` / `2v1` | `Embedded`, 0.02 s |

After the merge of main at `d43464bdf1` (PR 8945's support search), the
three rows stay green (48732931301). The `sweep` and `topo` slow sets fail
the same lists on the head and at that merge base (26 and 8).
