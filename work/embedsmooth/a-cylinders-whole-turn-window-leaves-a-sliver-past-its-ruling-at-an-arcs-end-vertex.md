---
id: a-cylinders-whole-turn-window-leaves-a-sliver-past-its-ruling-at-an-arcs-end-vertex
kind: issue
title: A cylinder face's walk window is its whole turn, so the cell past a shared ruling is a sliver; where the shared cell there is an arc's end vertex no heading reaches it, and the rounded octagon refuses at Interval
status: closed
opened: 2026-12-02
priority: P0
cost: M
refs: [three-fillet-bodies-embedded-at-f64-refuse-at-interval-on-pairs-untraced, the-filleted-drum-at-interval-refuses-on-a-straddling-rate-at-its-tangent-seam]
branch: embedsmooth/cylinder-window
closed: 2026-12-03
pr: 8114
---


## Finding

Split from `three-fillet-bodies-embedded-at-f64-refuse-at-interval-on-pairs-untraced`
(its section of 2026-12-02, lane sliver-heading, traced there in full).
`arcs_flanking_a_short_flat_fillet_whole`'s rounded octagon refuses at
`Interval` (`f64` Embedded, 6,334 / 6,092): `Uncertified`, wall
cylinder `3v1` against band `18v1` across `49v1`, 11,778 / 11,792 on
main since PR 8027. In 204 of the 206 unparted visits the cylinder's
cell is `u ∈ (6.28318530717954, 6.283185307179587)`, 4.7e-14 rad, the
cell past its ruling at the end of its whole-turn window
(`clearance::window_of` gives a cylinder `full_turn()`), presented with
no zero (`Zero::None`), because the shared cell there is the arc
`49v1` and the vertex it ends at on that ruling, not the ruling. The
band is presented by `Side(YLo)` 125 times, `Point(XLo, YLo)` 77 and
`Side(XLo)` 4.

PR 8027 made a zero side's heading read the chart's derivative across
it, which closed every other sliver of this kind; a `Zero::None`
reading has no side to read across. The cell holds nothing of the
face but its boundary's enclosure, and exists only because the window
runs past the face. PR 7786 (EMBEDWALK) narrowed a torus or spindle
face's window to the rectangle its boundary's pcurves span
(`cover::bounded_torus_window`); a cylinder's (and a cone's) window is
still its whole turn.

## What closing it takes

The octagon holds at `Interval` in every pose, and its row asserts so.
The window is `clearance.rs`, EMBEDWALK's ground: announce it on
EMBEDWALK's log.

## A second witness: the four-arc barrel's side walls at `Interval` (from EMBEDCORNER's trace, 2026-12-02)

With PR 8028's corner reading in, the four-arc barrel holds at `f64` in
every pose and refuses at `Interval` on cylinder `3v1` against cylinder
`4v1` across their line `14v1`, `4v1` presented with no zero on a
rectangle 2.8e-14 wide at `u = 2π`: this row's exit (the
three-fillet row's EMBEDCORNER section). Pinned there in
`a_four_arc_barrel_holds_at_f64_and_refuses_at_its_walls_seam_at_interval_in_every_pose`.

## Built

Branch `embedsmooth/cylinder-window`. A cylinder face's walk window in
`u` is the azimuth its boundary's chart images span, on the face's
bounded side, widened by the chord slack `π·envelope/r`
(`cover::bounded_chart_window`, read by `clearance::window_of`'s
cylinder arm through `within_turn`). The torus, the spindle sheet and
the cylinder share one door. `ChartChannels::of` is the one carrier
match, naming the channels each reads and the radius of each channel's
circle. Then come the side reading `cover::bounded_side_loops`, the
fold `cover::periodic_chart_window`, and one finisher,
`PeriodicChartWindow::finish`, which widens each channel read by
`cover::chord_slack`. The slack is guarded one way in every channel:
an envelope past half that circle's radius refuses. A face
with a ring, a loop that winds or does not close, an image that is not
a straight chart segment, an undecided side, or a span reaching a
period keeps the whole turn, so a drum's wall does.

Measured (release, the suite file's rows, both scalars, as built,
turned about a generic axis, mirrored, a hundred units off, and drawn
off the dyadic grid):

- the rounded octagon (`the_rounded_octagon_holds_at_both_scalars_in_every_pose`,
  new): `Embedded` in all sixteen; on main its `Interval` legs refuse
  `Uncertified Departure` on a wall cylinder against a plane across an
  edge in six of eight (both mirrored legs hold), at the default ε and
  at `1e-6`;
- the four-arc barrel (`a_four_arc_barrel_holds_at_both_scalars_in_every_pose`,
  renamed from its refusing pin): `Embedded` in all sixteen, with every
  cap against each corner patch it shares an arc with `Embedded` alone;
- the holed plate (`a_hole_a_millimetre_from_a_fillet_strip_is_embedded_in_every_pose`):
  `Embedded` in all four rigid poses at both scalars, where main's
  `Interval` turned legs refused at the depth floor; its refusal pins
  are dropped, and the measurement is recorded on
  `the-holed-plates-plane-against-its-strip-is-decided-at-the-depth-floor`.

The cone arm keeps the whole turn: the argument needs a radius floor
and a nappe guard there, filed as
`work/embedwalk/a-cone-faces-walk-window-is-its-whole-turn.md`.
