---
id: a-tiny-circles-far-side-gives-its-neighbour-a-short-arc
kind: issue
title: Beside a conic of a radius near the escalation, a touch's arc on the second conic can be too short
status: open
opened: 2026-12-24
priority: P3
---

Found in the second read of `ovoid/meeting-kind` (PR 10332), which counted
36 readings where the two ends fall on one place.

A touch gives the places where each curve stands clear of the other
(`curve_pair::Parting::ends`). A line and a conic have each their own. Of
two conics (`contact` in `crates/geom-brep/src/curve_pair/pose.rs`) the
second's are the feet of the first's. Where the first is a circle of radius
below the escalation `e`, it never gets `2e` away, both its ends are its far
side, and the foot of that is the touch itself. So the second's arc has no
length. Just above `e` it is a little short: at `1.05e` beside a unit
circle the foot is `4.46ε` from the touch, and the unit circle is within `ε`
of the small one out to `4.6ε`.

**What reads it.** `census::touch_answers` places a midpoint in the arc or
out of it. One that is wrongly out is read by its tangents, and a kiss can
then read as shared material. No wrong answer was found: pieces of radius
under `e` do not build, and 200 kisses of a unit piece with one of `1.002e`
to `1.2e`, the unit edge's midpoint `0` to `6ε` off the touch, never read as
shared.

**A fix.** Solve the second's ends on the second, as `line_clear_of` does
for a line: in closed form for two circles, and for an ellipse by the same
subdivision with the roles swapped.

**Done when** each end stands `2e` off the other curve, or as far as its own
curve gets, for a small circle and a thin ellipse as the first of two
conics.
