---
id: only-the-turn-about-a-faces-axis-is-divided-as-one
kind: issue
title: Only the turn about a face's axis is divided as one; whether a rim chord and the lattice can fold against each other along a chart's other axis is not measured
status: open
opened: 2026-12-15
priority: P3
cost: M
refs: [a-thin-torus-less-a-box-folds-past-its-rim-chord]
---


## Finding

`[mesh.sizing]`'s one division binds the turn about a face's axis of revolution: a face's rims and its lattice divide that turn together. Along the chart's other axis nothing is divided together, and a rim chord and the lattice's rows are still placed by separate rules there.

No fold is known there. What was read, on the test set (the implementer's figures, 2026-12-14): 114 lattice faces have a curved edge that holds the angle fixed (155 edges); on 27 of the edges no chord point stands on a row, and 4 have chord points with no row in their span; all mesh, 8 with correction rounds in rows built to take them.

The scope is limited on purpose. As one of the fork's designers records it, the principle stated for every axis was found false on the torus's seam meridian; the rounds are on `analysis/tesslane/fork12-problem`.

## Not measured

A body made to provoke it: the end of a pipe elbow near the elbow's axis, where a meridian edge's chords are long against a thin face.

## Done when

Such a body is built and either meshes or shows the fold, in which case the division's sentence is put to Ev for the second axis.
