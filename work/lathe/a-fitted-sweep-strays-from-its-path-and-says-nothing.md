---
id: a-fitted-sweep-strays-from-its-path-and-says-nothing
kind: issue
title: A station sweep's walls stray from the path between stations, and leave its ends off the path's direction, with nothing said to the caller
status: open
opened: 2026-12-23
priority: P1
cost: H
design: true
---

Filed by SECTARMS, 2026-12-23. Ev, on PR 10012, of the Klein bottle: "it
seems like the way the klein bottle is lofted is pretty busted and should
probably be rethought".

## What

`sweep::sweep_body` places the section at `n` stations and skins through
them at uniform parameters. The walls pass through the stations' sections,
and between them they go where the interpolation goes. The Klein loop (a
270° and a 90° arc of radius 1.2 m, 13 stations, v-degree 2, walls 50 mm
thick) leaves its start 1.24° off the path's direction, away from the bend,
and strays from the path by up to about 18 mm, near where the bend
reverses. Computed outside the kernel, on the centre line:

| stations | v-degree | farthest off the path | lean at the start |
|---|---|---|---|
| 9 | 2 | 51 mm | 3.6° |
| 13 | 2 | 18 mm | 1.2° |
| 13 | 3 | 13 mm | 6.3° |
| 17 | 3 | 7.2 mm | 2.0° |
| 33 | 3 | 1.8 mm | 0.17° |
| 65 | 3 | 0.45 mm | 0.004° |

The start lean (`S_v` = (−0.127, 0, 5.873)) and the crossing back over the
axis at z = 3.052 agree with what the kernel's own loft reads on PR 10012.
The strays were not measured on the kernel's surface.

The door returns a body and no measure of this. `crates/sweep/README.md`
[sweep.frame] says only that "the skin's fit pays for that a little", of
the stations' parameters.

## What needs deciding

What a station sweep promises about the path it is given: at its ends,
between its stations, and what it tells the caller. A path of lines and
arcs in one plane has an exact sweep already (`path_sweep`).

## Done when

The promise is on the README page, and the door keeps it or says how far
off it is.
