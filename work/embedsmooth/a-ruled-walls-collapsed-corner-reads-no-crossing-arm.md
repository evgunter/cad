---
id: a-ruled-walls-collapsed-corner-reads-no-crossing-arm
kind: issue
title: A ruled wall's collapsed corner bounds no curvature in its chart's cells, so its rims' crossings are unread and refused at rest
status: open
opened: 2026-12-20
priority: P1
cost: M
---


**What happens.** A v-degree-1 wall with a collapsed side that is not
flat, such as the quarter walls of
`a_joint_pinned_in_one_slab_only_refuses_at_degree_two_and_builds_at_one`
at v-degree 1 (`crates/sweep/tests/pinned_corners_at_the_loft_door.rs:188`),
has rims the contact reader reads to the corner: its pieces are decided
off zero (least sine about 0.99 at depth 8–9 on the plane rims) but each
crossing is levered at the walk's crossing arm
(`WedgeWalk::crossing_arm`, `crates/geom-brep/src/edge_wedge.rs:904`),
and the wall's arm is unread. `chart_arm_over`
(`crates/geom-brep/src/curvature_arm.rs:131`) asks the chart's cells
(`ChartArmCells::arm_within`, `crates/geom-brep/src/offset_meters.rs:1046`),
and the cell holding the collapsed side bounds no curvature: the chart
normal `S_u × S_v` vanishes along that side, so the cell bound reads
none (`ChartArmRefusal::Unbounded`), at the span cells and again at the
finer ones. Every piece then reads `contact_crossing` unread
(`classify`, `crates/geom-brep/src/contact.rs:765`), the end piece's
order-down read (`end_read`) has no arm to lever its quotient at, and
the rims are refused at rest (`SliverDihedral { check: Span }`, margin
`Invalid`).

**Why it is readable.** On a ruled wall `S = (1 − v)·A(u) + v·B(u)`
collapsed at `u₀` (`A(u₀) = B(u₀)`), `S_v = B − A` carries the factor
`(u − u₀)` and the normal `S_u × S_v = (u − u₀)·S_u × (B − A)/(u − u₀)`
tends to `A′(u₀) × B′(u₀)`, one direction whatever the approach: the
wall's curvature is bounded at the corner though its cells bound none.
A cell flat by its net already reads no curvature there
(`flat_cell`, PR for `an-unread-edge-is-left-unmarked-not-refused-at-rest`);
a curved ruled wall needs its normal read with the factor divided out,
as a cone's ruling and a spindle's meridian are in the reader's
`Field`.

**Done when** a ruled wall's collapsed corner bounds its curvature off
the divided normal, and the row above builds at v-degree 1.
