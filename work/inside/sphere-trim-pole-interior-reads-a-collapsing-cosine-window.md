---
id: sphere-trim-pole-interior-reads-a-collapsing-cosine-window
kind: issue
title: sphere_chart_trim asks whether a pole lies inside a meridian edge on the cosine-window margin, which reads Zero for a pole definitely inside a narrow edge
status: closed
opened: 2026-10-25
priority: P3
cost: M
closed: 2026-12-23
---



Found by PRED's D46 dimension verdicts (the audit's F26,
`docs/predicate-dimension-audit.md`).

## What

`crates/topo/src/solid_contain.rs` `sphere_chart_trim`, on each
boundary meridian edge of a sphere face whose turn is `Short`, asks
whether a pole lies strictly inside the edge under
`bool_sphere_trim_pole_interior`:
`Margin::levered(pole·m̂ − cos(w/2), R)`, `m̂` the edge's mid-direction
and `w` its span. That is the cosine-window construction the audit's F8
retired elsewhere. For a pole an angle `δ` inside an end the margin is
about `R·sin(w/2)·δ`, where the point deviation is the arc `R·δ`. On a
narrow edge (`w/2 ≲ √(Kε/R)`, about 1e-4 at `R = 1` and the default
band) every interior pole reads Zero, and so does one near the ends of
an edge just short of a whole turn.

`Zero` is taken as "at an end, or outside". A pole the edge holds would
then be missed: the latitude fold reads only the boundary levels, and
the face's window would stop short of the pole by up to `R·w/2`, so a
point of the face nearer the pole than that reads outside the window.

## Reachability

Unverified by a run. By reading, `chord_join::face_azimuth_window`
refuses a meridian edge through a pole (it has no closed-form chart
image across the pole), which sends the face out of the class first, so
the misread may be masked today. The margin is wrong whether or not a
later step masks it.

## What would close it

Decide the membership on the signed chord to the nearer end, as
`geom_brep::props::curved`'s `span_membership` does for the same
question on the flux lane (`props_meridian_pole`): it has the sign of
the cosine test and the size of the point deviation. Pin it with a
narrow meridian edge through a pole, probed at a point of the face
nearer the pole than its ends.

**Re-cited (onedoor/carrier-and-window, 2026-11-03).** `chord_join::face_azimuth_window` is now `topo::chart_window::face_azimuth_window`.

## Evidence added 2026-12-12 (ONEROUND, `oneround/pole-meter`)

The same form was re-posed in props on PR 9018:
`geom_brep::props::curved::span_membership`. Its sign is now the chord to
the span's midpoint against the half-span's chord `2·sin(dt/4)` for a span
up to half a turn, and the chord to the gap's midpoint against
`2·sin((τ − dt)/4)` past it. Each slope at the ends is at least
`cos(π/4)`.

That PR's review measured the two signs against exact membership over
800,000 unit directions:
- the new sign is wrong only within 4.8e-16 rad of a span end;
- the old cosine-window sign is wrong up to 1.3e-8 rad from one.

Row `props_sphere_pole_arc::a_pole_in_a_narrow_notch_of_a_large_circle_reads_off_the_arc`
goes red under the old sign at ε 1e-9 and 1e-12.

The same chord form serves `bool_sphere_trim_pole_interior`, levered by
`R`, with its margin then a distance. It is not changed there: the path
is INSIDE's.

## Closed (`boxes/one-chart-window`, 2026-12-23)

`sphere_chart_trim` and its predicate `bool_sphere_trim_pole_interior` are
deleted. The latitudes of a meridian edge are its stored chart image's, so
nothing asks whether a pole is inside its span.
