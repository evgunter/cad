---
id: cone-cylinder-levers-at-the-extent-not-the-circle-station
kind: issue
title: cone×cylinder levers its tilt at the extent, not at the coaxial circles' station
status: open
opened: 2026-10-07
priority: P3
cost: E
---

## What

`cone_cylinder_section` (`crates/geom-brep/src/intersect.rs`) reads
`coc_axes_parallel` and the coaxial row's separation range
(`separation_range` over `|s| ≤ extent`) at the operand extent from the
apex. The served circles stand at `±R·cot α`, which `coc_station_reach`
already requires to be inside the extent, so a consumed point of the
served object travels at most the station, not the extent. The excess
escalates poses whose circles stand within the band (PR 4280's
differential: 444 of the coc family's good-input escalations after the
range fix).

## The shape of a fix

Read the separation range over `|s| ≤ |R·cot α|` once the station
is decided inside the extent, so the coaxial row levers the served
circles' own travel.

## What the function reads now (SECT, 2026-12-23)

`cone_cylinder_section` takes the region (an `ExtentBall`) and reads the
coaxial row's separation over the region's own window along the cone's
axis (`separation_swing`), and admits each nappe's circle by that same
window (`coc_station_reach`). What is left of this row: the window still
reaches past the stations of the circles it admits, and
`coc_axes_parallel` still levers the tilt at the region's far side from
the apex. The offset lane reaches the function only through the section
value, over the moved edge's ball.

Moved from LEVER to HONE on 2026-11-20, by `git mv`, when LEVER merged into HONE: LEVER held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONE carries.
