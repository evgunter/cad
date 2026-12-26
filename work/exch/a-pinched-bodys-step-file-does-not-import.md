---
id: a-pinched-bodys-step-file-does-not-import
kind: issue
title: A body pinched to two vertices at one point writes a STEP file that our importer refuses, on an edge of length zero
status: open
opened: 2026-12-25
priority: P2
cost: M
---

## Scene

A block x and y from -2 to 2, z from 0 to 1, less a cylinder of radius 0.5 about
the z axis, and a `Split` by the plane that holds the bottom rim's tangent at
azimuth 0.4 and leans 0.3 into the bore. The half that holds the rim is pinched at
the touch to two vertices at one point. It validates, meshes and is written by
`step_string`. `import_step` of that text refuses:

> step import: assembling entity #110: the minted edge's description does not
> certify: this edge's parameter interval is not shown to run forward (length 0 m)

A `Subtract` of a big block with the same face gives a body pinched alike, and its
file refuses in the same words. The other half comes back, and so do both halves
with the plane 0.1 further in. Found by the review of PR 11226, measured again in
its lane.

## Why

Not traced. Likely: the file states two vertices with one position, and the import
makes an edge between them, or takes the rim, which runs from one to the other
round the whole circle, for an edge that starts and ends at one parameter.

## Done

When the file comes back as a body with the two vertices, and of the same volume.
Whether another program reads the file was not tried.
