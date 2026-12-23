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

`cone_cylinder_section` (`crates/geom-brep/src/intersect.rs`) reads the
coaxial row's swing (`separation_swing`) over the region's window along
the cone's axis, run out to the station `±R·cot α` of each circle it
lists, and `coc_axes_parallel` at the region's far side from the apex.
A consumed point of a listed circle travels at most its station. The
excess escalates poses whose circles stand within the band (PR 4280's
differential, which read both over the far side's distance: 444 of the
coc family's good-input escalations).

The offset lane reaches the function through the section value, over the
moved edge's region (`offset_derive`), and through `pose_route` →
`route_pose`, over the old edge's.

## The shape of a fix

Read the swing over the listed circles' stations alone, so the coaxial
row levers the served circles' own travel. An empty list still claims
that the region holds no section, which the window's reading carries.

Moved from LEVER to HONE on 2026-11-20, by `git mv`, when LEVER merged into HONE: LEVER held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONE carries.
