---
id: a-placed-ellipse-cuts-interval-area-is-an-ulp-of-its-axis-at-the-apexs-distance
kind: issue
title: A placed cone face's Interval area is as wide as an ulp of its axis at the apex's distance
status: open
opened: 2026-12-24
priority: P3
cost: E
---


An ellipse arc's points are read off its centre's foot on the cone
(`Arc::of`, `crates/geom-brep/src/props/cone_shape.rs`, through
`Real::cone_foot`). At `Interval` that door reads exact expansions only
where every input is a stated point. A turned cone's axis is not: a unit
vector is an enclosure an ulp wide. So a placed face's centre takes the
plain formulas, and its offset is as wide as the axis' ulp times the
centre's distance from the apex.

## Measured

Metre walls cut by a plane leaning by 0.5, turned 1.3 rad and moved
600 m (`a_cone_face_reads_no_datum_at_a_lever.rs`), the area's width over
the area:

| half angle | apex at | at home | placed |
|---|---|---|---|
| 1e-3 | 1 km | 3.1e-14 | 5.5e-12 |
| 1e-5 | 100 km | 3.0e-14 | 6.6e-10 |

A wall between two rims is as wide since a cone face reads its strip: a
ruling sweeps the area its stand turns it by, where it counted none before.
At `k·(p × q)` its swing is read off the same foot: 1.9e-12 of the area with
the apex at 100 m, 1.7e-10 at 100 km, and 3e-9 on a needle a metre long and a
millimetre across at its rim.

The enclosures hold their references and the `f64` readings miss by under
4e-16, so nothing is decided wrongly by it: P3.

## Cure

`Real::cone_foot` at `Interval` read as the tilted-axis lane is making
`Real::axis_foot` read (branch `nearpoint/cylinder-axis`): the foot
exactly at the inputs' middles, and then each input's own width times the
foot's derivative over the box. The axis' width would still be levered by
the height, but once, and along the axis alone where the height is what it
moves. The anchor's own foot, whose width is the flux's at the same poses,
is read by the same door.
