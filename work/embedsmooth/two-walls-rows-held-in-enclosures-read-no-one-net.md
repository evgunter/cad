---
id: two-walls-rows-held-in-enclosures-read-no-one-net
kind: issue
title: Two walls that meet smoothly along a row held in enclosures wider than points are not shown to read it on a finished body
status: open
opened: 2026-12-23
priority: P1
cost: M
---


**What is left** (2026-12-25). Two walls that meet *smoothly* along a row
held in wide boxes. The reader compares each wall with the edge and never
with the other wall's copy of the row, along a line, a spline and an arc
(PRs 10661 and 10925; `net_cover`, `crates/geom-brep/src/contact.rs`), so
nothing asks for one net and the comparison this row was filed on
(`Posed::same_row`, `SpanLocate::same_structure`) is gone. A touch over a
wide box is read where its sine is zero as a formula (PR 10606). Fixtures
read so (`a_touch_along_an_arc_is_proved_over_a_wide_box`). No finished body
has been shown to.

**Done when** a loft at `Interval` with a smooth strut or rim held in boxes
wider than points finishes at rest, and
`a_twisted_loft_holds_along_its_seams_at_both_scalars` has been run again.

## As filed (2026-12-23)

Two walls' shared strut was read only where both nets held the row value for
value, which no enclosure wider than a point does, so a loft at `Interval`
with a strut curved along `v` had its struts unread. With an unread edge
refused at rest, these rows of `crates/sweep/tests/` turned red:
- `a_lofts_chart_ends_read_as_placed`: `a_loft_over_a_box_finishes_at_its_taker`,
  `a_point_interval_loft_finishes_at_its_taker_and_holds_its_volume`,
  `a_split_rims_cut_is_never_read_as_a_chart_end`
- `check_seven_over_a_box_review::a_body_and_its_interval_lift_record_check_seven_alike`
- `self_intersection_proves_injectivity`: `a_370_degree_flat_ribbon_reads_violated`,
  `a_closed_spine_reads_violated_top_against_bottom`,
  `a_long_helical_sweep_certifies_within_the_default_budget`,
  `the_half_turn_helixs_caps_hold_against_its_walls_at_both_scalars`,
  `the_s_duct_walls_hold_against_themselves`, and beside other causes
  `a_twisted_loft_holds_along_its_seams_at_both_scalars`
- `a_wall_against_itself_at_its_collapsed_side`: the pinned square's
  struts at `Interval`, beside its collapsed corner's rims.

## Update (2026-12-24): PR 10036 replaces the question

Ev decided on PR 10036 that each wall is compared with the edge and never
with the other wall's copy of the row, so no identity is to be carried and
`same_row` goes. A lane sent to build one stopped before any code. What it
measured, with the refusal patch, default ε, on main `14ab0bb8604` and on
PR 10036's head `cb69f0cc21` alike:

- Of the rows listed above, those with no collapsed side now pass, but
  one. The point-interval loft's struts are carried by the turn bound.
- The one still red, `a_twisted_loft_holds_along_its_seams_at_both_scalars`,
  reads no crossing arm on its struts, which is
  `the-skinned-scenes-twisted-loft-is-refused-at-rest-its-arms-unread`. That
  arm is read since, in boxes too, so with PR 10036 this row is to be run
  again.
- The pinned square's reds are the collapsed corner's.

So this row no longer holds up the refusal at rest.

## Read 2026-12-26 (nothing run)

Would a green run of `a_twisted_loft_holds_along_its_seams_at_both_scalars`
show a finished body? No. The test
(`crates/sweep/tests/self_intersection_proves_injectivity.rs`) builds through
`sweep::test_support::loft_body_construction`, which leaves the body in
construction state, and asks `pair_report` for `Holds` on its four seams. It
never asks for a finish. Its operand is lifted from f64 literals
(`lift_sections`, `lift_places`), so its boxes likely start as points. Its
seams turn by about 51° by its own doc, so they are not smooth.
`loft_body_construction`'s doc also says that at `Interval` check 7's
quadrature refuses a NURBS wall "whose pcurve endpoints are not exact
structure". `a_loft_over_a_box_finishes_at_its_taker`
(`a_lofts_chart_ends_read_as_placed.rs`) does ask for a finished volume over a
box about 1.2, so that sentence does not hold of every boxed loft.
So the first half of "Done when" needs a test of its own: that taker's route,
with a loft whose strut or rim is smooth.

## 2026-12-29: every test listed above passes with the refusal on

At 1e-9, 1e-6 and 1.37e-12 with an unread edge refused at rest,
`a_twisted_loft_holds_along_its_seams_at_both_scalars` among them (the count
on `an-unread-edge-is-left-unmarked-not-refused-at-rest`). The pinned square's
is the exception, for its collapsed corner. The other half of **Done when**, a
smooth strut in boxes wider than points on a finished body, was not tried.
