---
id: a-cylinders-whole-turn-window-leaves-a-sliver-past-its-ruling-at-an-arcs-end-vertex
kind: issue
title: A cylinder face's walk window is its whole turn, so the cell past a shared ruling is a sliver; where the shared cell there is an arc's end vertex no heading reaches it, and the rounded octagon refuses at Interval
status: dispatched
opened: 2026-12-02
priority: P0
cost: M
refs: [three-fillet-bodies-embedded-at-f64-refuse-at-interval-on-pairs-untraced, the-filleted-drum-at-interval-refuses-on-a-straddling-rate-at-its-tangent-seam]
branch: embedsmooth/cylinder-window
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
