---
id: two-walls-rows-held-in-enclosures-read-no-one-net
kind: issue
title: Two walls' shared strut held in enclosures wider than points reads no one net, so an Interval loft's struts are unread
status: open
opened: 2026-12-23
priority: P1
cost: M
---


**What happens.** The contact reader takes a strut between two spline
walls as a row of both charts only where the two nets hold the same row
value for value (`Posed::same_row`, `crates/geom-brep/src/contact.rs`),
each value one point on both sides (`SpanLocate::same_structure`). A loft
held at `Interval` with a strut curved along `v` holds its walls' control
points in boxes wider than points, so two walls holding one row of boxes
are told no identity and `net_cover` answers nothing. The strut falls to
the turn bound, which does not carry it (`wedge_chart_span`, margin
`Invalid`). It stands unmarked today, and with an unread edge refused at
rest the body is refused.

A row held in points is read, an arc's included: `same_row` compares the
control points and weights as the chart holds them, and not their
products `w·P`, which an enclosure forms wider than a point.

**Why equal boxes are not enough.** Two equal boxes hold two rows that
need not be one: the reading would take a member's row on one wall for
another member's on the other. The identity is structural (the loft
solves the row once and gives it to both walls) and is not carried to the
reader.

**Rows red under the refusal** (local census at the merge of
`origin/main` that brought PR 9677's shared rows, which is where these
turned; `crates/sweep/tests/`):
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

**Done when** two walls stated on one row are read as one net at an
enclosure scalar from what states them, not from their boxes, and the
rows above read.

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

So this row no longer holds up the refusal at rest. What is left of it: two
walls that meet *smoothly* along a row held in wide boxes have no reading
on main. PR 10661 carries the rule in PR 10036's place, so it is to be closed on such a body.
