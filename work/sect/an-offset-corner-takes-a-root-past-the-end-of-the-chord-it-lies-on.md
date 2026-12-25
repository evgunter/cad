---
id: an-offset-corner-takes-a-root-past-the-end-of-the-chord-it-lies-on
kind: issue
title: An offset that built refuses VertexDisagreement: the corner's root on a section's chord is the nearest over the whole section, past the chord's end
status: open
opened: 2026-12-25
priority: P1
cost: M
---

`offset_derive::plane_spline_root` takes, of a moved plane's roots along a
spline edge, the one nearest the old corner's parameter, over the carrier's
whole domain. Until PR 10717 a chord on a spline wall stored its net cut to
the chord, so a root past the chord's other end was not on the carrier. It is
now, and where it is the nearer one the corner takes it.

## The body

The square loft of degree 3 through half-widths 0.852, 1.19943, 1.0757 and
1.0141 at z = -1, -1/3, 1/3 and 1: each wall climbs steeply to a peak near
z = -0.36 and falls gently after it. Take away, at the default ε:

1. everything above the plane `y + 0.3 (x - 0.3) = 1.1982`, a flat across the
   top of the +y wall's bulge;
2. everything past `x = 0.3`.

The side cut meets the wall in one curve, which the flat's plane crosses
twice, at z = -0.425 and z = -0.304. The wall is kept on both sides, a chord
each. Then `replace_face_offset` moves the flat inward:

| Move | PR 10717's first parent, `62ec8c7e05^1` | main, `7f737785e` |
|---|---|---|
| -0.15 | builds; volume 6.088421970509, the direct cut's 6.088421970509 | `VertexDisagreement`, gap 1.3259 |
| -0.10 | builds; volume 6.105684484285, the direct cut's 6.105684484284 | `VertexDisagreement`, gap 1.0208 |
| -0.03 | builds; volume 6.114942971938, the direct cut's 6.114942971938 | builds; the direct cut's volume |

The gap at -0.15 is the distance between the two crossings, z = -0.835 and
z = 0.491: the upper corner took the lower one's.

## What is not known

No wrong body was seen. The corner's candidates are held to each other within
ε, and that is what refuses. If every candidate of a corner took the same
wrong root, nothing here would say so. That was not looked for.

## The rule (SECT, 2026-12-25)

The corner is the root that the old corner moves to as the face moves. The
old corner is at height 0 over the old plane and the moved plane at height d,
so the travel goes the way the height changes toward d, and the corner is the
first root met that way, wherever the chord ends. An outward move runs on past
the old end, as it does now. Where the height's rate at the old corner is in
the band the way is undecided, and where the curve turns back before d there
is no root: each refuses typed. A closed section goes round once at most.
