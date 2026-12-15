---
id: a-spline-face-short-of-its-collapsed-side-is-not-run-on
kind: issue
title: A spline face whose stored end stops short of its collapsed side is refused Structural, its edges not run on
status: open
opened: 2026-12-13
priority: P3
cost: H
---


## Finding

Moved here from
`two-spline-walls-tangent-along-a-smooth-edge-refuse-the-departure-there`
when that row closed (2026-12-13). It was left by the collapsed-side
fix (PR 8893).

`reaching_its_singular_points` refuses a spline face whose stored end
stops short of its collapsed side: it is `Structural` for the whole face,
and `ends_on_collapse` does not run its edges on. One point of a net's
iso answers for no other point, so the strip between the stored end and
the side cannot be read off one point, as a sphere's parallel can.
Reading it needs the strip's image measured whole.

No fixture stops short: the dome's stored ends reach the bound.
`injective::presentation_rows::a_spline_face_short_of_its_collapsed_side_is_not_run_on`
pins the refusal.
