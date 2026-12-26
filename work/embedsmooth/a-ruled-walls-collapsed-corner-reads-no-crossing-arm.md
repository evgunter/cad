---
id: a-ruled-walls-collapsed-corner-reads-no-crossing-arm
kind: issue
title: A ruled wall's collapsed corner bounds no curvature in its chart's cells, so its rims' crossings are unread
status: closed
opened: 2026-12-20
priority: P1
cost: M
branch: embedsmooth/corner-arms
closed: 2026-12-24
pr: 10554
---


**What happens.** A v-degree-1 wall with a collapsed side that is not
flat, such as the quarter walls of
`a_joint_pinned_in_one_slab_only_refuses_at_degree_two_and_builds_at_one`
at v-degree 1 (`crates/sweep/tests/pinned_corners_at_the_loft_door.rs`),
has rims the contact reader reads to the corner: its pieces are decided
off zero (least sine about 0.99 at depth 8–9 on the plane rims) but each
crossing is levered at the walk's crossing arm
(`WedgeWalk::crossing_arm`, `crates/geom-brep/src/edge_wedge.rs`),
and the wall's arm is unread. `chart_arm_over`
(`crates/geom-brep/src/curvature_arm.rs`) asks the chart's cells
(`ChartArmCells::arm_within`, `crates/geom-brep/src/offset_meters.rs`),
and the cell holding the collapsed side bounds no curvature: the chart
normal `S_u × S_v` vanishes along that side, so the cell bound reads
none (`ChartArmRefusal::Unbounded`), at the span cells and again at the
finer ones. Every piece then reads `contact_crossing` unread
(`classify`, `crates/geom-brep/src/contact.rs`), the end piece's
order-down read (`end_read`) has no arm to lever its quotient at, and
the rims are refused at rest (`SliverDihedral { check: Span }`, margin
`Invalid`).

**Why it is readable.** On a ruled wall `S = (1 − v)·A(u) + v·B(u)`
collapsed at `u₀` (`A(u₀) = B(u₀)`), `S_v = B − A` carries the factor
`(u − u₀)` and the normal `S_u × S_v = (u − u₀)·S_u × (B − A)/(u − u₀)`
tends to `A′(u₀) × B′(u₀)`, one direction whatever the approach: the
wall's curvature is bounded at the corner though its cells bound none.
A cell flat by its net already reads no curvature there
(`flat_cell`, PR 9707);
a curved ruled wall needs its normal read with the factor divided out,
as a cone's ruling and a spindle's meridian are in the reader's
`Field`.

**The same corner at `Interval`.** The pinned square's wall
(`a_pinned_corners_wall_is_embedded_at_interval_as_built_and_far_out`,
`crates/sweep/tests/a_wall_against_itself_at_its_collapsed_side.rs`)
has a rim against its turned cap plane that ends at the collapsed
corner. `end_read` (`crates/geom-brep/src/contact.rs`) concedes the
sine's lower orders there only when every coefficient is exactly zero,
since the norms' bound is unbounded where the chart's normal vanishes;
at `Interval` the order-0 coefficient at that end reads
`[0, 4.4e-15]`, an enclosure of the zero the collapse makes, not the
zero itself, so the end is not conceded and the rim is refused at rest
(`contact_touch`, margin `Invalid`, at every ε). Under the refusal it went red when PR 9707
merged `origin/main` at `ed7d45b3f2`; the branch's own head
`8dc300c08c` passed it (hosted probe 50692858722). Read structurally,
the end lies on the chart's collapsed side, where `S_v` is identically
zero, so the order-0 coefficient there is zero whatever its enclosure;
that fact, read off the chart instead of off the coefficients' values,
concedes the end.

**And at `f64`.** `a_pinned_corners_wall_is_embedded_at_its_collapsed_side_at_f64`
(the same file, turned about a generic axis) holds its corner's control
points equal only to rounding: the order-0 coefficient reads `-9.1e-17`,
the norms' bound is unbounded there, and the end is not conceded. The
same structural reading concedes it.

**The rims of a collapsed arc wall** read no arm in the same way: a
lune's (`a_lunes_wall_is_embedded_at_its_collapsed_sides_at_f64`,
`pinned_corners_build::a_half_disc_turned_about_its_chord_builds_a_lune`,
`::a_half_disc_turned_in_the_last_slab_builds_a_lune_on_a_straight_slab`),
`::a_pinned_sub_arc_joint_builds_as_a_pinned_corner`'s and
`a_loft_turning_past_a_full_turn_crosses_itself`'s, each refused at rest
with its crossing arm unread.

**Done when** a ruled wall's collapsed corner bounds its curvature off
the divided normal, an end on a collapsed side is conceded by the side
and not by its coefficients' exactness, and the rows above build.

## Closed

A wall ruled along a side that is one point is read with the vanishing
factor divided out of the ruling, to whatever order it vanishes
(`geom_core::spline::cell_second_quotients_and_ruled`, `PatchCell::divided`), so
the cells at the corner bound their curvature. The lune rows and the
loft past a full turn build with an unread edge refused at rest, and the
first corner of the full turn's pinned vertex reads its arm.

What is left went to rows of its own:

- the end on a collapsed side:
  `an-end-on-a-collapsed-side-is-conceded-by-its-coefficients-not-its-side`;
- the sub-arc joints, whose stored control points part by an ulp beside
  the corner: `a-pinned-arcs-control-points-part-by-an-ulp-beside-its-corner`.
