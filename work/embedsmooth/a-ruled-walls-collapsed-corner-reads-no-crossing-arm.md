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

**The same corner at `Interval`.** The pinned square's wall
(`a_pinned_corners_wall_is_embedded_at_interval_as_built_and_far_out`,
`crates/sweep/tests/a_wall_against_itself_at_its_collapsed_side.rs:208`)
has a rim against its turned cap plane that ends at the collapsed
corner. `end_read` (`crates/geom-brep/src/contact.rs:803`) concedes the
sine's lower orders there only when every coefficient is exactly zero,
since the norms' bound is unbounded where the chart's normal vanishes;
at `Interval` the order-0 coefficient at that end reads
`[0, 4.4e-15]`, an enclosure of the zero the collapse makes, not the
zero itself, so the end is not conceded and the rim is refused at rest
(`contact_touch`, margin `Invalid`, at every ε). It went red when this
PR merged `origin/main` at `ed7d45b3f2`; the branch's own head
`8dc300c08c` passed it (hosted probe 50692858722). Read structurally,
the end lies on the chart's collapsed side, where `S_v` is identically
zero, so the order-0 coefficient there is zero whatever its enclosure;
that fact, read off the chart instead of off the coefficients' values,
concedes the end.

**Done when** a ruled wall's collapsed corner bounds its curvature off
the divided normal, an end on a collapsed side is conceded by the side
and not by its coefficients' exactness, and both rows above build.
