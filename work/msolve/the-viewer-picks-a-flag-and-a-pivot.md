---
id: the-viewer-picks-a-flag-and-a-pivot
kind: unit
title: the viewer picks a flag (a face, then an edge) and a pivot (a face, then a vertex, or a rim), and mates and draws both
status: closed
opened: 2026-12-24
priority: P1
cost: M
closed: 2026-12-25
pr: 11086
---


## What

Split from `flag-and-pivot-pose-kinds`, whose kernel half builds the two
kinds. The viewer compiles against them. Nothing in it writes one, and how
it shows a document that holds one is not tested.

## Owed

- The mate tool's pick: a face and then one of its edges is a flag, a face
  and then one of its vertices is a pivot, and so is a circular edge, a
  cone or a torus.
- The snap that seats a copy by a mate of either kind, and the marks that
  draw one.
- The placement editor's rows for the one value each leaves: a flag's
  slide along its line, a pivot's spin.
- "This side level with that side" from two picked faces, which is a flag
  cut from two planes (`PoseDef::Cut`).

PLACING and CHROME hold parts of this ground
(`python3 scripts/work.py territory --files -`): announce it there first.
