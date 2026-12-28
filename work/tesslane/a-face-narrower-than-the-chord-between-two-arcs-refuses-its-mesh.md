---
id: a-face-narrower-than-the-chord-between-two-arcs-refuses-its-mesh
kind: issue
title: A curved strip narrower than the chord refuses its mesh ChordLensUncut, though a finer chord meshes it
status: open
opened: 2026-12-28
priority: P3
cost: M
---


Found by a review of a shell (SHELL), and measured on main `0a429e6f53a` at
ε 1e-9.

## The body

An outline in millimetres, (4.0836, 0) (25.2954, 0) (25.2954, 2.9231)
(18.2805, 2.9231) (18.2805, 5.2288) (4.0836, 5.2288), turned part of the way
round x = 0 and shelled 1.459 mm thick with its face at radius 25.2954 open.
There the hollow is a slot 2.9231 − 2 × 1.459 = 0.0051 mm wide. The shell is
valid at tier 3 and has the volume of the drawing.

## What the mesh does

`mesh::tessellate` refuses with `ChordLensUncut` on one face and edge:

| chord | turns that refuse |
|---|---|
| up to 0.007 mm (at 177.09°) | none |
| 0.01 mm | all of 12 from 60° to 270° |
| 0.1 mm | 60°, 170°, 177.09°, 179°, 181° and 200°, and not 90°, 120°, 150°, 175°, 180° or 270° |

With a wall of 0.5, 1, 1.3 or 1.4 mm the slot is wider, and both chords mesh.

## Where to look

Two arcs about one axis bound the slot, 0.0051 mm apart. Where their chords
do not start together, one arc's points stand between the other's chord and its
arc, and each cut moves that to the next chord until the rounds
(`lens::MAX_LENS_ROUNDS`) are spent. A guess, not traced. Arcs about one axis
could be cut at the same angles, or the refusal could say that a finer chord
helps, since here it does.
