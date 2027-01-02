---
id: a-fitted-sweep-strays-from-its-path-and-says-nothing
kind: issue
title: A station sweep's walls stray from the path between stations, and leave its ends off the path's direction, with nothing said to the caller
status: closed
opened: 2026-12-23
closed: 2026-12-28
priority: P1
cost: M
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
| 33 | 3 | 1.8 mm | 0.19° |
| 65 | 3 | 0.45 mm | 0.017° |

The start lean (`S_v` = (−0.127, 0, 5.873)) and the crossing back over the
axis at z = 3.052 agree with what the kernel's own loft reads on PR 10012.
The strays were measured on the kernel's own walls on 2026-12-27
(`sweep_geometry` on the same path): the centre lines agree with the
table, whose last two leans that run corrected, and a wall strays more
than the centre line, 21.6 mm where that strays 17.7.

The door returns a body and no measure of this.

## What it comes to

`[sweep.frame]` says what a sweep along a path is, and a surface fitted
through placed sections is a loft. `sweep_body` is that loft under a
sweep's name. Two more things that its body depends on, and that a sweep's
must not:

- how the path's curve is parameterised. The same two arcs sampled by arc
  length stray 20.9 mm and lean 1.15° at 13 stations and degree 2;
- the roll, which each step between stations approximates. On the tour's
  twisted cubic 6 stations end 0.097° off parallel transport, and 17 end
  0.001° off (a replica of the algorithm, not the kernel).

More stations are no cure on a path whose curvature jumps: at degree 3 the
stray falls only as the square of the spacing.

No document and no Python call reaches `sweep_body`. Its callers are tests,
an example, the STEP elbow fixture and two scenes of the tour.

## Done when

- `sweep_body` and `sweep_geometry` are gone, and so is the prose that a
  fit through stations is the sweep (`crates/sweep/src/skin.rs`).
- `sweep_places` stays, for a loft along a curve. Its frames are the
  path's own at each place, however many places are asked for.
- Each caller says what it is: the tour's spring a screw, a bend a turn of
  `path_sweep`, and the twisted duct and the spline-wall fixtures lofts.
- `docs/KERNEL-VERBS.md` lists a sweep along a free curve as an operation
  that the kernel does not have, with that loft as what serves meanwhile.

## Closed (2026-12-28)

`sweep_body` and `sweep_geometry` are gone. Each caller says what it is: the
narration's bend is a turn of `path_sweep`, and the twisted duct, the elbow
of the STEP fixture, the spline-wall fixtures and the tour's spring along a
helix are lofts, on the planes of `sweep_places`. The spring beside that one
is a screw (NEWVERBS). `docs/KERNEL-VERBS.md` lists the
sweep along a free curve.

One part of *Done when* is a row of its own, since it changes what the carry
refuses: a place's frame still depends on how many places are asked for
(`a-frame-carried-along-a-curve-rolls-by-how-many-places-are-asked`).
