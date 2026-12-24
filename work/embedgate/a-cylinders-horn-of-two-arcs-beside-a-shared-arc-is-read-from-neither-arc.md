---
id: a-cylinders-horn-of-two-arcs-beside-a-shared-arc-is-read-from-neither-arc
kind: issue
title: A cylinder face's horn between two curves, neither a parallel, is read from neither where one of them is shared
status: open
opened: 2026-12-23
priority: P3
cost: M
---

## Finding

A cylinder face between two curves that leave a vertex `V` along one ray, neither
of them a parallel (two plane sections of a rod tangent at a point of its wall),
is read by no corner where the pair shares one of the two:

- `horn_beside` reads such a horn on a plane alone;
- `reading_in` gives two tangent curves no reading on a chart with a periodic
  axis;
- `horn_graph` and `present_line_corner` need a straight side, a parallel here.

At `V` alone it is read, about its ray (`horn_ray`).

No body measured has one. The ridge this was filed for has a parallel for one of
its two, and is read
(`a-cylinders-horn-of-a-parallel-and-a-curve-is-read-by-no-corner`).

## What is missing

The plane's argument (`a-horn-of-two-arcs-on-a-plane-is-read-from-neither-arc`)
on the cylinder's chart. The bend and the depth are chart readings on any
surface, and a cylinder's chart is flat. What the argument does not cover is the
copies by whole turns.
