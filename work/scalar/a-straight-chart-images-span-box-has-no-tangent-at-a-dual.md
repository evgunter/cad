---
id: a-straight-chart-images-span-box-has-no-tangent-at-a-dual
kind: issue
title: A straight chart image's span box has no tangent at a dual: the amplitude's root is taken at zero
status: closed
opened: 2026-12-04
priority: P2
cost: C
closed: 2026-12-24
pr: 10797
---


## Finding

Read off the code, and seen once on hosted CI.

`crates/geom-brep/src/pcurve_cache.rs` `harmonic_span_box` computes each
channel's amplitude as `(a.powi(2) + b.powi(2)).sqrt()` and reads it
three times: in `implicit::chord_dip_charge(amp, t1 - t0)`, in
`.max(T::zero() - amp)` and in `.min(amp)`. An iso line or an iso rim
has `a = b = 0` in both channels: every side of a torus, cylinder or
sheet wall. At a dual the root is then taken at an exact zero, and
`Dual::sqrt` divides the tangent by `r + r = 0` (`geom-core/src/dual.rs`,
"At the kink `a = 0` the derivative channel poisons itself"): `0/0`,
whatever tangent the coefficients carry, since the square's tangent
`2a·a'` is zero at `a = 0`. The
poison rides the dip charge into both ends of the box, so
`Pcurve::closed_form_span_box` returns a box whose value channel is the
base build's and whose tangents are not numbers, and
`topo`'s `cover::periodic_chart_window` (the face cover's torus arm, at
`ScalarLanes`, which a dual meets) carries them into the window, the
`Cover::patch` built on it and the face's box.

The value is right: with `a = b = 0` the amplitude is identically zero
along any family that keeps the image straight, and the box is the
linear part's, whose tangent is the linear part's.

Evidence: the first spelling of
`cover::chart_window_slack_rows::a_duals_window_is_its_base_builds_at_the_bands_allowance`
(PR 8186) built its two images with `a = b = 0` and a tangent on every
other number; its value assertions passed and no window end had a
tangent above zero in magnitude (probe run 47297171636). The row now
gives each channel a small swing, so it does not cover this.

## What would close it

The amplitude of a channel whose `a` and `b` are structurally zero is
zero with no root taken (the channel's own form says which it is:
`Pcurve::iso_line_form`, or a zero test on the coefficients' structure
bracket, as `cover::bounded_side_loops` reads straightness), and a row
at `Dual64` on a real torus wall asserting every end's tangent is the
linear part's.

## Built (2026-12-24, `scalar/the-easy-owed-re-entries`)

`pcurve_cache::coefficient_span` reads a channel whose `a` and `b` are both
zero in value as the hull of its two end values, with no root taken. The
choice is on the value alone (DL5.3), so a parameter that moves another slot
changes nothing, and one that swings the channel reads a slope between the
box's two sides
(`rate_rows::a_swung_straight_channels_box_reads_a_slope_between_its_sides`).
No `f64` or `Interval` value moves.

`crates/sweep/tests/a_torus_walls_boxes_move_with_the_model.rs` differences
every side's box on an elbow whose ends and radii move, and
`rate_rows::a_straight_channels_box_reads_each_slot_as_its_linear_part` reads
a four-slot dual; both are red with the root put back. `cover.rs`'s `wall`
fixture is straight again, and its row does not show this: the window's fold
reads a straight stretch by its two ends (`cover/stretches.rs`) and not by
this box. Nothing is left here; the covers' own root at zero is
`a-support-across-a-circles-zero-swing-has-no-tangent-at-a-dual`.

## Closed by PR 10797 (2026-12-24)

Nothing is left here. (SCALAR orchestrator)
