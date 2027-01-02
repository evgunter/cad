---
id: a-searched-root-starts-from-an-azimuth-that-is-itself-wide-over-an-enclosure
kind: issue
title: At Interval a searched root starts from the azimuth of the harmonic's extreme, a wide enclosure where the harmonic is shallow, so its midpoints show no sign and a right answer refuses
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by the second review of PR 11711 (`oneround/conic-root-slacks`,
head `22c3ef5aca`). The counts are the reviewer's, against main
`bbff9690f1`.

## The finding

`curve_face::circle_roots::roots_between_extremes` bisects a conic's two
roots between the extremes of its first harmonic, from
`Azimuth::of(h.sin_part, h.cos_part)`. At `Interval` that azimuth is an
enclosure, and a wide one where the harmonic is shallow. Every midpoint of
the search is then as wide, the residual over it holds both signs, and the
bracket stays open over a stretch that covers arcs far from the root.

**Demonstrated:** a circle against a wall at ε 1e-9, on exact inputs, the
arc `[2.5805, 2.7501]`, its roots at 5.405 and −0.242: refused. The residual
at the search's midpoint reads `[−1.03e-5, 9.8e-6]`, on a turn where it is
never more than 4.7e-7 in size. That the start is the cause of the others
below is by reading.

**Arcs clear of every root by 0.05 rad**, against walls, spheres, tori and
cones, that main answers with no meeting and this head refuses:

| ε | exact inputs | ±1e-14 | ±1e-11 |
|---|---|---|---|
| 1.37e-12 | 26 of 1,706 | 27 of 1,962 | not run |
| 1e-9 | 2 of 1,785 | 9 of 1,777 | 20 of 2,121 |
| 1e-6 | 0 of 1,857 | 0 of 1,857 | 1 of 1,853 |

**Arcs with a crossing on them**, against a parallel torus: of those that
main answers this head refuses 174 of 925 at 1.37e-12 and ±1e-14, and 196
of 973 at 1e-9 and ±1e-11. It answers 338 and 216 that main refuses. No
crossing is passed over at any width.

## What would close it

The two extremes only bracket the root: any scalar at which the residual
has a proved sign serves as an end. So the search can start from a point
scalar inside the azimuth's enclosure, with its sign proved there, and
every midpoint after it is a point too.

**Done when** the arc above is answered at `Interval`, and a row counts what
is refused of arcs that `f64` answers.
