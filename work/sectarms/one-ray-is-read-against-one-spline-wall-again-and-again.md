---
id: one-ray-is-read-against-one-spline-wall-again-and-again
kind: issue
title: One ray is read against one spline wall again and again
status: open
opened: 2026-12-29
priority: P3
cost: M
---

## What

Uniting the two ends of a square barrel and then its middle reads 629 rays against
spline walls, and only 226 of them differ: the same ray against the same face is
read about three times over (counted on the pose of
`a-loft-cut-in-three-takes-forty-five-seconds-to-unite`, corners computed, ε 1e-9).
The readings are by `geom_brep`'s patch walk
(`crates/geom-brep/src/curve_face/line_patch.rs`), under `point_in_solid_faces`.

It cost most of a minute while some of those readings spent the walk's whole cap.
None does on these poses now, so this is what is left to save, and it is small.

## Done when

One operation reads a ray against a face once, or a note here says why the
repeats differ.
