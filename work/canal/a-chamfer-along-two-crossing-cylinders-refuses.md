---
id: a-chamfer-along-two-crossing-cylinders-refuses
kind: issue
title: a cross-hole in a shaft cannot be chamfered: the edge where two crossing cylinders meet has no chamfer
status: parked
opened: 2026-12-23
priority: P0
cost: M
blocked_on: [a-fillet-along-two-crossing-cylinders-refuses, a-grown-chamfers-far-feet-can-meet]
refs: [a-fillet-along-two-crossing-cylinders-refuses, chamfer-ends-in-a-curved-end-face]
---

Measured on main `312541cf0e` through the Python door, release build, ε 1e-9.

## Witness

A shaft of radius 10 mm with a cross-hole of radius 3 mm through its
axis, the hole's two rims chamfered at 0.5 mm. The drilled shaft builds;
the chamfer refuses after 8.1 s: "an edge's support pair has no chamfer
band" (`crates/sweep/src/blend/battery.rs`, `CHAMFER_SUPPORTS`: plane–plane
and cylinder–plane square to the axis are the only two arms).

Breaking the edge of a cross-hole is one of the commonest operations on a
turned part, and there is no other spelling of it.

## Decided

Ev, PR 10289: the setback is the straight-line distance from the edge, in
the plane square to it (`crates/sweep/README.md`, "What a blend means").

## What it takes

A band ruled between two feet curves, one on each cylinder, at the
setback the chamfer's contract states. Its two trims are curves on the
cylinders, not circles, so the band is a ruled spline surface and its
trims take the certified lanes the fillet's do.

It waits, too, for the reading that keeps two far stretches of one band
apart, without which a wrong body could be carved
(`a-grown-chamfers-far-feet-can-meet`).

## Done when

The witness chamfers at every ε the suite runs, validates and meshes
closed.
