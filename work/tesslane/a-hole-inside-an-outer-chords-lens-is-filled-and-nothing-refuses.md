---
id: a-hole-inside-an-outer-chords-lens-is-filled-and-nothing-refuses
kind: issue
title: A small hole wholly inside an outer chord's lens is meshed filled on its planar faces: tessellate returns Ok with a mesh that is not the body's
status: closed
opened: 2026-12-08
priority: P1
cost: E
refs: [8761]
branch: tesslane/a-ring-outside-its-face-refuses
closed: 2026-12-08
pr: 8771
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

## The unit: it refuses (dispatched 2026-12-08); the cure is the chord pass's cut

Both designers of fork 11, asked, agree on three things (rounds 8 and 9). The chord pass's cut weighed for `a-shallow-frustum-walks-into-a-fold` mends this body (computed: the outer chord is cut at the hole's azimuths and the hole is then inside the outer polygon), and it waits on Ev with `[ev]` PR 8761. A refusal is owed before that and does not wait: no ratified sentence allows `Ok` with a mesh `check_mesh` rejects, and a refusal decides nothing Ev is asked. And it belongs where the fill is decided, `crates/mesh/src/region.rs`, which the planar and the chart lane both classify through and which already holds the sibling refusal `require_a_region`; it must not be able to refuse a face that meshes right today.

So this row's unit is the refusal, and the row closes when the body above refuses typed. The mending is the frustum row's.

Two forms the designers offered, as notes for the unit and not a ruling: (1) each ring's points lie inside its outer loop's chorded polygon, and the loops do not cross; (2) after the fill, every boundary side crossed an odd number of times has a kept triangle on its face's side and none on the other, which also catches a hole that lands inside another hole's chords and needs the loop's direction where the fill runs. Not measured, named by a designer: a cone face on the chart arm with a small hole in a rim chord's lens, whose triangulation runs in the unrolling with the same fill.

Tier: single review, FULL, Fable 5.2. The claim to falsify is that it refuses no face that meshes right today, which reading the diff cannot settle.

## Band (the orchestrator, 2026-12-08)

P1. It is a wrong answer returned as `Ok`, which is P0's "a live wrong answer" in kind; it is banded with `a-body-thinner-than-delta-meshes-inside-out-and-nothing-refuses-it` (P1), the other mesh that goes wrong silently only where a feature is smaller than δ. If the viewer's or the export's δ reaches a hole's size on ordinary parts, it is P0.

## Closed (2026-12-08, PR 8771)

`region::require_fill_bounds_face` refuses `ChordedLoopsDoNotBoundFace` where two sides traversed once have the fill on different hands, read last in each lane; the disc plate's hole, a hole in a crescent's concave arc, the cone pocket and an obliquely cut cylinder's pocket (the reviewer's witness: the chart lane had the same silent wrong mesh on a cylinder face) refuse at the coarse δ and mesh at the fine ones (`crates/mesh/tests/a_ring_outside_its_face_refuses.rs`). It mends nothing; the cure is the chord-pass rule of `[ev]` PR 8761 (`a-shallow-frustum-walks-into-a-fold`). What the reviews found beside it is `the-planar-lane-reads-no-ring-orientation`.
