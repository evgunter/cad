---
id: a-hole-inside-an-outer-chords-lens-is-filled-and-nothing-refuses
kind: issue
title: A small hole wholly inside an outer chord's lens is meshed filled on its planar faces: tessellate returns Ok with a mesh that is not the body's
status: open
opened: 2026-12-08
priority: P1
cost: M
design: true
refs: [8761]
---


Found by the pieces-a-turn traces (`how-few-pieces-a-turn-the-angular-cap-can-allow`, "Traces", 7g), run to test a hazard a designer of fork 11 read but could not answer (`docs/DESIGN-FORK-LOG.md`, row 8761). Measured on main `a4eed2641a7` at N = 8, local debug runs.

## The body

The unit circle extruded by 0.1 (`bulge_loop` through (±1, 0)), with a through-hole of radius 0.01 centred 0.97 from the axis at azimuth 22.5°. At a coarse δ the outer rim takes 8 chords and 22.5° is the middle of the chord from 0° to 45°. The octagon passes 0.924 from the axis there, so the hole's polygon lies wholly outside the outer polygon, and no two chords cross.

## What it answers

| δ | `mesh::tessellate` | the two planar faces (1v1 at z 0.1, 2v1 at z 0) |
|---|---|---|
| 1e9, 1, 0.1 | `Ok` | 12 triangles each, area 2.82871: the octagon's 2.82843 plus the hole's octagon, 0.00028. Two triangles of each cover the hole's centre. The hole is filled, while its wall (faces 5v1, 6v1, 8 triangles each) is meshed. `validate::check_mesh` on the result reads `MismatchedWinding { edge: (2, 14) }` |
| 0.01 | `Ok` | 24 rim points, closed, no triangle over the hole's centre, area 3.10555. Right |

The same body at δ 1e9 with the hole moved: centred 0.90 (inside the octagon) it meshes closed, 16 triangles a face, area 2.82814 (the octagon less the hole), right; centred 0.924 (straddling the chord) it refuses `Triangulation { face: 1v1 }`, which is `a-thin-arc-bounded-face-refuses-as-corrupt-geometry-at-a-coarse-delta`'s class and trace 7a's.

## Why it matters

`tessellate` returns `Ok` with a mesh that is not the body's and is not closed-and-wound, and nothing in the mesher refuses it. A plate with a small hole near its rim is an everyday part; it goes wrong when the hole is smaller than the sag of the rim's chord beside it, so at a δ larger than the hole.

## Not read

Why the planar lane fills it (its even-odd fill against loops that do not nest as the chart's do: by reading, not traced). Whether any caller runs `check_mesh` on what `tessellate` returns before using it. A hole only partly in the lens that does not straddle a chord's line. A hole in a cylinder or cone face beside a rim.

## The cure (fork 11, `[ev]` PR 8761)

The hole's boundary points stand past the outer chord with their feet inside it, so the chord pass's cut as weighed for `a-shallow-frustum-walks-into-a-fold` reads this body; both designers are asked whether the rule as worded cures it and whether a refusal is owed in the planar lane meanwhile. `design: true` until PR 8761 is answered.

## Band (the orchestrator, 2026-12-08)

P1. It is a wrong answer returned as `Ok`, which is P0's "a live wrong answer" in kind; it is banded with `a-body-thinner-than-delta-meshes-inside-out-and-nothing-refuses-it` (P1), the other mesh that goes wrong silently only where a feature is smaller than δ. If the viewer's or the export's δ reaches a hole's size on ordinary parts, it is P0.
