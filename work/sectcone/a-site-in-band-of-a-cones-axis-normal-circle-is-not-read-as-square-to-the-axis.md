---
id: a-site-in-band-of-a-cones-axis-normal-circle-is-not-read-as-square-to-the-axis
kind: issue
title: A plane read square to a cone's axis stands the axis-normal circle in, and nothing reads a site in band of that circle as the join's square-to-axis section end
status: open
opened: 2026-12-17
priority: P3
cost: M
refs: [conic-pairs-on-the-value-moved-two-band-edge-refusals-and-boss-unions-section]
---


Filed by the fix pass of PR 9526 (`sectcone/judge-7354-moves`), from its
review.

## What

PR 9526 types a pierce site read in band of a stood-in circle as the
join's own reading, `JoinError::SectionEndEscalated { SquareToAxis }`
with its lever (`topo` `boolean/join.rs` `carried_site_refusal`). The
stood-in circles it covers are listed in one place,
`join.rs` `stood_in_circle_plane`: today only plane × cylinder's
`PlaneCylinderSection::Rim`. Plane × torus's `ConcentricCircles` is
being added by `sectcone/plane-torus-on-the-value`.

The cone has the same stand-in: a plane read square to a cone's axis
(`pn_axis_normal` Zero) is cut in its axis-normal circle
(`geom_brep` `intersect.rs` `PlaneConeSection::AxisNormalCircle`).
Plane × cone is not on the carried lane: the value reads it
`Elsewhere` (`pair_section.rs`, `Arm::PlaneCone`), and the Boolean
reads it off the table's own plane × cone reading
(`section_table.rs` `SectionTable::plane_cone`, `join.rs`
`pk_section`). Nothing has measured how a site in band of the
axis-normal circle refuses there, and no row reaches it.

## Owed

Pose a cone cut by a plane turned `t` off square with `t·r` at the
zero band's edge (the shape of `sweep`'s `section_end_poses` Boolean
poses, with a cone for the cylinder) and read where it refuses. If a
site read in band of the circle refuses as the section's own
coincidence (`Coincidence(Section, Moot)`, the `MEET` lever), type it
as the plane read square, either in `stood_in_circle_plane` once plane
× cone rides the carried lane or at the plane × cone lane's own site
reading, through the same test (`chord_join::input_miss`).

- 2026-12-18 (`sectcone/plane-cone-on-the-value`): plane × cone now rides
  the carried lane (`PairPose::PlaneCone`, `PlaneConePose::section()`), and
  `pk_section` and `SectionTable::plane_cone` are gone. The arm this item
  owes is `stood_in_circle_plane`'s, on `PlaneConeSection::AxisNormalCircle`,
  still unwritten and still unmeasured; the row above is still owed first.
