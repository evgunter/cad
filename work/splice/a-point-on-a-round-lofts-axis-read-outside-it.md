---
id: a-point-on-a-round-lofts-axis-read-outside-it
kind: issue
title: A point on a round loft's axis read outside it, so a ball there made wrong Booleans, certified: a refused stretch of no width was moved to the ray's far end
status: closed
opened: 2026-12-25
closed: 2026-12-25
priority: P0
cost: E
---

Found by the slow rows run for the review of PRs 10836 and 10837, at main
3f1bfd0b36. Neither PR bears on it.

## What was wrong

A ball of radius 0.25 at `(0, 0, 1)`, inside the lofted cylinder of radius 1
and height 2 (`sweep::test_support::lofted_cylinder`), at ε 1e-9: the union was
two solids of volume 6.3486, the meet was empty and the difference left the
cylinder whole. Each came back as a finished body with a certified volume.
`spline_subtract_intersect_census::every_op_of_a_spline_operand_refuses_typed_or_builds_right`
was red on it, in the slow set.

`point_in_solid` answered `Out` at every point tried on the axis (63 heights), and
rightly at the 568 points scanned off it. The schedule's first ray runs along `x`, so from the
axis it meets the seam that two walls share exactly.

## The cause

`geom-brep`'s `curve_face::on_span` clips a refused stretch to the span. It told
a stretch standing past an end by `b - a <= 0`, and answered that end's reach.
A stretch of no width *inside* the span passes that test too. The patch walk
(`line_patch`) refused the crossing at the chart's side as it should, and on a
vertical side its stretches were `(1.0, 1.0)`, so the clip moved them to the
ray's far end, 1.887. `topo::solid_contain::spline_crossings` then rightly found
that stretch clear of the face and dropped it, and a crossing was lost in
silence. The clip's text came with PR 7577; when a Boolean first turned wrong
by it was not looked for.

## Closed

PR 10861 (a97180843) replaced the clip by `curve_face::held_to`, for windows
over a box, and so closed this at `f64`, which its body did not know. Its first parent gives
the wrong union and it gives the right one. On main 907688377 every point of the
scan is right, on this loft and on a cone-shaped one.

The rows that hold it:

- `curve_face::window_rows::a_window_of_no_width_inside_the_span_stays_where_it_is`
- `sweep::all a_ball_on_a_round_lofts_axis_is_inside_it`
